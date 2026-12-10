//! A built course as a folder: what `parameter build` writes.
//!
//! Every course file a body can load becomes a standard JavaScript module at
//! the same path with `.js` added, so `src/01-higher/topic.mdx` is built to
//! `src/01-higher/topic.mdx.js`. A module imports another by a relative path,
//! so the folder can be served from anywhere, or read from disk. Every image,
//! sound, and video under the source folder is copied beside its module.
//! `course.json` describes the course: its topics, their edges, and each
//! question with its check and the module of its prompt.
//!
//! The modules import what a player provides, `react`, `react/jsx-runtime`,
//! and `parameter`, by those bare names. A page maps them with an import map.

use std::fs;
use std::path::{Path, PathBuf};

use parameter_course::{Check, Course, Diagnostic, Error, FileKind, kind_of};
use serde::Serialize;

use crate::{Addresses, CompiledMdx, build_course, err};

/// The file in a built folder that describes the course.
pub const DESCRIPTION: &str = "course.json";

/// How the modules in a built folder import what the player provides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppImports {
    /// By the bare names `react`, `react/jsx-runtime`, and `parameter`, for a
    /// player that maps them with an import map. This is what
    /// `parameter build` writes.
    Bare,
    /// As files in this folder of the output, by a relative path: `parameter`
    /// is imported from `<folder>/parameter.js`. Whoever loads the modules
    /// writes those files. The render check uses this, since Node has no
    /// import map.
    Folder(String),
}

/// What was written.
#[derive(Debug, Default)]
pub struct Dist {
    /// What did not build. The rest of the course is written anyway.
    pub failures: Vec<Diagnostic>,
    /// The course path of every lesson and prompt that built: the modules a
    /// player shows.
    pub bodies: Vec<String>,
    /// How many modules were written.
    pub modules: usize,
    /// How many media files were copied.
    pub media: usize,
}

/// Build `course` from its compiled MDX and write it to `out`, which must be
/// empty or not yet exist.
pub fn write_dist(course: &Course, compiled: Vec<CompiledMdx>, out: &Path, app: &AppImports) -> Result<Dist, Error> {
    let built = build_course(course, compiled, &Relative { app });
    let mut dist = Dist {
        failures: built.failures,
        ..Dist::default()
    };
    fs::create_dir_all(out).map_err(|error| err(format!("{}: {error}", out.display())))?;
    for (path, code) in &built.modules {
        write(out, &format!("{path}.js"), code.as_bytes())?;
        dist.modules += 1;
    }
    // A module for each media file a script imports: its address.
    for path in &built.media {
        let file = path.rsplit('/').next().unwrap_or(path);
        let code = format!(
            "export default new URL({:?}, import.meta.url).href;\n",
            format!("./{file}")
        );
        write(out, &format!("{path}.js"), code.as_bytes())?;
        dist.modules += 1;
    }
    // Every media file in the source folder, including the ones a Markdown
    // image names, which are not imports.
    for path in media_files(&course.root, &course.manifest.src)? {
        let bytes = fs::read(course.root.join(&path)).map_err(|error| err(format!("`{path}`: {error}")))?;
        write(out, &path, &bytes)?;
        dist.media += 1;
    }
    dist.bodies = course
        .body_paths()
        .into_iter()
        .filter(|path| built.modules.contains_key(path))
        .collect();
    write(out, DESCRIPTION, description(course).as_bytes())?;
    Ok(dist)
}

fn write(out: &Path, path: &str, bytes: &[u8]) -> Result<(), Error> {
    let file = out.join(path);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(|error| err(format!("{}: {error}", parent.display())))?;
    }
    fs::write(&file, bytes).map_err(|error| err(format!("{}: {error}", file.display())))
}

/// Every image, sound, and video under the source folder, by course path.
fn media_files(root: &Path, src: &str) -> Result<Vec<String>, Error> {
    let mut found = Vec::new();
    let mut pending: Vec<PathBuf> = vec![root.join(src)];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            if name.to_string_lossy().starts_with('.') {
                continue;
            }
            if path.is_dir() {
                pending.push(path);
            } else if let Ok(relative) = path.strip_prefix(root) {
                let relative = relative.to_string_lossy().replace('\\', "/");
                if matches!(kind_of(&relative), Some(FileKind::Media(_))) {
                    found.push(relative);
                }
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Addresses for a built folder: a relative path to the other file's module.
struct Relative<'a> {
    app: &'a AppImports,
}

impl Addresses for Relative<'_> {
    fn course(&self, importer: &str, path: &str, _kind: FileKind) -> String {
        format!("{}.js", relative(importer, path))
    }

    fn app(&self, importer: &str, module: &str) -> String {
        match self.app {
            AppImports::Bare => module.to_string(),
            AppImports::Folder(folder) => format!("{}.js", relative(importer, &format!("{folder}/{module}"))),
        }
    }
}

/// The path from one file to another, both relative to the same folder, as
/// an import writes it.
pub(crate) fn relative(from: &str, to: &str) -> String {
    let from: Vec<&str> = from.split('/').collect();
    let from = &from[..from.len() - 1];
    let to: Vec<&str> = to.split('/').collect();
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts = vec![".."; from.len() - shared];
    parts.extend(&to[shared..]);
    let joined = parts.join("/");
    if joined.starts_with("..") {
        joined
    } else {
        format!("./{joined}")
    }
}

// `course.json`. It is a contract with every player, so it is written from
// these structs and not from the library's own types, which can change.

#[derive(Serialize)]
struct Description<'a> {
    format: u64,
    name: &'a str,
    title: &'a str,
    description: &'a str,
    authors: &'a [String],
    license: Option<&'a str>,
    repository: Option<&'a str>,
    topics: Vec<TopicEntry<'a>>,
}

#[derive(Serialize)]
struct TopicEntry<'a> {
    name: &'a str,
    title: &'a str,
    requires: &'a [String],
    practice: &'a [String],
    aliases: &'a [String],
    /// The numbers on the topic's path, outermost first. Empty when the
    /// author numbered nothing.
    order: &'a [u32],
    /// The module of the lesson, or null for a topic with no lesson.
    lesson: Option<String>,
    questions: Vec<QuestionEntry<'a>>,
}

#[derive(Serialize)]
struct QuestionEntry<'a> {
    name: &'a str,
    /// The module of the prompt.
    prompt: String,
    /// Topics this question exercises besides the ones its topic names.
    practice: &'a [String],
    check: CheckEntry<'a>,
}

#[derive(Serialize)]
struct CheckEntry<'a> {
    #[serde(flatten)]
    kind: KindEntry<'a>,
    /// The score at which an answer passes.
    pass: f64,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum KindEntry<'a> {
    Exact {
        accept: &'a [String],
    },
    Choice {
        choices: &'a [String],
        answer: &'a str,
    },
    #[serde(rename = "self")]
    SelfRate {
        criterion: &'a str,
    },
    Custom,
}

/// `course.json` for `course`: Player API 1, "A built course".
pub fn description(course: &Course) -> String {
    let text = serde_json::to_string_pretty(&describe(course)).unwrap_or_default();
    format!("{text}\n")
}

fn describe(course: &Course) -> Description<'_> {
    let manifest = &course.manifest;
    let topics = course
        .topics
        .values()
        .map(|topic| TopicEntry {
            name: &topic.id,
            title: &topic.title,
            requires: &topic.requires,
            practice: &topic.practice,
            aliases: &topic.aliases,
            order: &topic.order,
            lesson: (!topic.lesson.is_empty()).then(|| format!("{}.js", topic.lesson_path())),
            questions: course
                .question_order
                .get(&topic.id)
                .into_iter()
                .flatten()
                .filter_map(|name| course.questions.get(name))
                .map(|question| QuestionEntry {
                    name: &question.id,
                    prompt: format!("{}.js", question.file),
                    practice: &question.practice,
                    check: CheckEntry {
                        kind: match &question.check {
                            Check::Exact { accept } => KindEntry::Exact { accept },
                            Check::Choice { choices, answer } => KindEntry::Choice { choices, answer },
                            Check::SelfRate { criterion } => KindEntry::SelfRate { criterion },
                            Check::Custom => KindEntry::Custom,
                        },
                        pass: question.pass,
                    },
                })
                .collect(),
        })
        .collect();
    Description {
        format: manifest.format,
        name: &manifest.name,
        title: &manifest.title,
        description: &manifest.description,
        authors: &manifest.authors,
        license: manifest.license.as_deref(),
        repository: manifest.repository.as_deref(),
        topics,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relative_import_is_from_the_importing_file() {
        assert_eq!(relative("src/a/topic.mdx", "src/a/Balance.tsx"), "./Balance.tsx");
        assert_eq!(relative("src/a/q/question.mdx", "src/a/Balance.tsx"), "../Balance.tsx");
        assert_eq!(
            relative("src/a/topic.mdx", "src/components/Listen.tsx"),
            "../components/Listen.tsx"
        );
        assert_eq!(
            relative("src/topic.mdx", "__app/react/jsx-runtime"),
            "../__app/react/jsx-runtime"
        );
    }

    #[test]
    fn a_built_folder_holds_every_module_the_media_and_a_description() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/equations");
        let course = Course::load(&root).0.unwrap();
        // What the MDX compiler makes of each body, near enough: the imports kept.
        let compiled: Vec<CompiledMdx> = course
            .mdx_sources()
            .unwrap()
            .into_iter()
            .map(|body| {
                let code = body
                    .source
                    .lines()
                    .filter(|line| line.starts_with("import "))
                    .collect::<Vec<_>>()
                    .join("\n");
                CompiledMdx {
                    path: body.path,
                    code: format!("{code}\nimport {{jsx}} from \"react/jsx-runtime\";\nexport default function MDXContent() {{ return null }}\n"),
                }
            })
            .collect();
        let out = std::env::temp_dir().join(format!("parameter-dist-{}", std::process::id()));
        let _ = fs::remove_dir_all(&out);
        let dist = write_dist(&course, compiled, &out, &AppImports::Bare).unwrap();
        assert!(dist.failures.is_empty(), "{:?}", dist.failures);
        assert_eq!(dist.bodies.len(), course.body_paths().len());

        let lesson = fs::read_to_string(out.join("src/01-foundations/02-equality/topic.mdx.js")).unwrap();
        assert!(lesson.contains("from \"./Balance.tsx.js\""), "{lesson}");
        assert!(lesson.contains("from \"react/jsx-runtime\""), "{lesson}");
        assert!(out.join("src/01-foundations/02-equality/Balance.tsx.js").is_file());
        // A Markdown image is not an import, and its file is copied all the same.
        assert!(out.join("src/01-foundations/02-equality/scale.svg").is_file());

        let description: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(out.join(DESCRIPTION)).unwrap()).unwrap();
        assert_eq!(description["name"], "parameter/equations");
        assert_eq!(description["format"], 5);
        let one_step = description["topics"]
            .as_array()
            .unwrap()
            .iter()
            .find(|topic| topic["name"] == "solving/one-step")
            .unwrap();
        assert_eq!(one_step["requires"][0], "foundations/equality");
        assert_eq!(one_step["lesson"], "src/02-solving/01-one-step/topic.mdx.js");
        assert_eq!(one_step["questions"][0]["check"]["kind"], "exact");
        let _ = fs::remove_dir_all(&out);
    }
}
