//! The one pass over a course folder.
//!
//! The pass finds every topic and question by its file, `topic.mdx` or
//! `question.mdx`, reads their headers, checks that
//! every link in a body leads to a file in the course, and checks the graph.
//! It keeps going after a problem so that one bad file does not hide the
//! next. The app loads a course from the same pass and refuses the course
//! when the pass reports an error. `parameter check` prints the report.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::files::{FileKind, import_target, kind_of, link_target, resolve};
use crate::graph::{Edges, check_edges};
use crate::manifest::{CourseManifest, DEFAULT_SRC, MANIFEST, load_course};
use crate::parse::{
    Check, QUESTION_FILE, Question, Reference, TOPIC_FILE, Topic, load_topic, ordered_name, read_question, references,
    valid_id,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The app does not open the course.
    Error,
    /// The app opens the course. The author probably did not mean this.
    Warning,
}

/// One thing wrong with a course, and the file it is in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    /// Path relative to the course root, using `/`.
    pub path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub diagnostics: Vec<Diagnostic>,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != Severity::Error)
    }
}

/// The records that parsed.
#[derive(Default)]
pub(crate) struct Files {
    pub course: Option<CourseManifest>,
    pub topics: BTreeMap<String, Topic>,
    /// Question name, the topic's name and then the question's path under
    /// the topic, to its record.
    pub questions: BTreeMap<String, Question>,
    /// Topic name to its question paths, in the order they are asked.
    pub question_order: BTreeMap<String, Vec<String>>,
}

/// One MDX file of a course: a lesson, a prompt, or a snippet.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CourseBody {
    /// The file, relative to the course.
    pub path: String,
    /// Its text.
    pub source: String,
}

/// Visit the course and collect every problem.
pub fn validate(root: &Path) -> Report {
    let (_, diagnostics) = read(root);
    Report { diagnostics }
}

/// Visit the course. The records are usable when no diagnostic is an error.
pub(crate) fn read(root: &Path) -> (Files, Vec<Diagnostic>) {
    let mut pass = Pass {
        root,
        files: Files::default(),
        diagnostics: Vec::new(),
        placed: BTreeMap::new(),
        aliases: BTreeMap::new(),
        src: DEFAULT_SRC.to_string(),
    };
    if !root.is_dir() {
        pass.fault(None, format!("{} is not a directory", root.display()));
        return (pass.files, pass.diagnostics);
    }
    // With no usable manifest, the pass still looks in the default source
    // folder, so that one problem does not hide the rest.
    let src = match load_course(root) {
        Ok(course) => {
            let src = course.src.clone();
            pass.files.course = Some(course);
            src
        }
        Err(error) => {
            pass.fault(Some(MANIFEST.into()), error.message);
            DEFAULT_SRC.to_string()
        }
    };
    pass.src = src.clone();
    if root.join(&src).is_dir() {
        for marker in [TOPIC_FILE, QUESTION_FILE] {
            if root.join(&src).join(marker).is_file() {
                pass.fault(
                    Some(format!("{src}/{marker}")),
                    format!("{marker} goes in a folder of its own inside `{src}/`"),
                );
            }
        }
        pass.group(&src, &[], &[]);
        if pass.placed.is_empty() {
            pass.fault(
                Some(src.clone()),
                format!("`{src}/` has no topics. A topic is a folder that holds {TOPIC_FILE}"),
            );
        }
    } else {
        pass.fault(
            Some(src.clone()),
            format!("`{src}/` is missing. It is the folder that holds the course's topics"),
        );
    }
    for (alias, name) in pass.aliases.clone() {
        if pass.placed.contains_key(&alias) {
            let dir = pass.placed[&name].clone();
            pass.fault(
                Some(format!("{dir}/{TOPIC_FILE}")),
                format!("alias `{alias}` on `{name}` is the name of a topic"),
            );
        }
    }
    pass.check_graph();
    let Pass {
        files, mut diagnostics, ..
    } = pass;
    diagnostics.sort_by(|left, right| {
        left.severity
            .cmp(&right.severity)
            .then(left.path.cmp(&right.path))
            .then(left.message.cmp(&right.message))
    });
    diagnostics.dedup();
    (files, diagnostics)
}

struct Pass<'a> {
    root: &'a Path,
    files: Files,
    diagnostics: Vec<Diagnostic>,
    /// Topic name to the directory it was found in, including a topic whose
    /// header did not parse.
    placed: BTreeMap<String, String>,
    /// Alias to the topic that lists it.
    aliases: BTreeMap<String, String>,
    /// The source folder, relative to the course root.
    src: String,
}

/// A question, before it is read.
struct Found {
    /// One `(number, name)` for each folder from the topic down to the
    /// question. Questions are asked in this order.
    order: Vec<(u32, String)>,
    /// Its path under the topic, without the order numbers.
    stem: String,
    /// Its folder, relative to the course. Its links are relative to it.
    dir: String,
}

impl Pass<'_> {
    fn fault(&mut self, path: Option<String>, message: String) {
        self.diagnostics.push(Diagnostic {
            severity: Severity::Error,
            message,
            path,
        });
    }

    fn warn(&mut self, path: Option<String>, message: String) {
        self.diagnostics.push(Diagnostic {
            severity: Severity::Warning,
            message,
            path,
        });
    }

    /// A folder above the topics: the source folder itself, or a group inside
    /// it. `names` and `numbers` are the path so far, without and with the
    /// order numbers.
    fn group(&mut self, dir: &str, names: &[String], numbers: &[Option<u32>]) {
        for path in entries(&self.root.join(dir)) {
            let Some(entry) = content_name(&path) else {
                continue;
            };
            let relative = format!("{dir}/{entry}");
            if !path.is_dir() {
                continue;
            }
            let (number, name) = ordered_name(&entry);
            if !valid_id(name) {
                // A folder's name is part of a topic's name only when a topic
                // is in it. Any other folder, of pictures or notes, is the
                // author's to name.
                let holds = path.join(TOPIC_FILE).is_file()
                    || path.join(QUESTION_FILE).is_file()
                    || !markers_inside(&path).is_empty();
                if holds {
                    self.fault(Some(relative), format!("`{entry}` is not a usable name"));
                }
                continue;
            }
            let mut names = names.to_vec();
            names.push(name.to_string());
            let mut numbers = numbers.to_vec();
            numbers.push(number);
            if path.join(TOPIC_FILE).is_file() {
                self.topic(&relative, &names.join("/"), &numbers);
            } else if path.join(QUESTION_FILE).is_file() {
                self.fault(
                    Some(format!("{relative}/{QUESTION_FILE}")),
                    format!("this question is not in a topic. A topic is a folder that holds {TOPIC_FILE}"),
                );
            } else {
                self.group(&relative, &names, &numbers);
            }
        }
    }

    fn topic(&mut self, dir: &str, name: &str, numbers: &[Option<u32>]) {
        let record = format!("{dir}/{TOPIC_FILE}");
        if let Some(other) = self.placed.insert(name.to_string(), dir.to_string()) {
            self.fault(
                Some(record),
                format!("topic `{name}` is in two places: `{other}` and `{dir}`"),
            );
            return;
        }
        if self.root.join(dir).join(QUESTION_FILE).is_file() {
            self.fault(
                Some(format!("{dir}/{QUESTION_FILE}")),
                format!("this folder is topic `{name}`. A question is a folder of its own inside the topic"),
            );
        }
        match fs::read_to_string(self.root.join(&record)) {
            Ok(text) => match load_topic(name, &text) {
                Ok(mut topic) => {
                    topic.dir = dir.to_string();
                    // The order counts only when the author numbered something.
                    if numbers.iter().any(Option::is_some) {
                        topic.order = numbers.iter().map(|number| number.unwrap_or(u32::MAX)).collect();
                    }
                    for alias in &topic.aliases {
                        if let Some(other) = self.aliases.insert(alias.clone(), name.to_string()) {
                            self.fault(
                                Some(record.clone()),
                                format!("alias `{alias}` is on both `{other}` and `{name}`"),
                            );
                        }
                    }
                    if topic.lesson.is_empty() {
                        self.warn(
                            Some(record.clone()),
                            format!("topic `{name}` has no lesson below its header"),
                        );
                    }
                    let lesson = topic.lesson.clone();
                    self.check_references(dir, &lesson, &record);
                    self.files.topics.insert(name.to_string(), topic);
                }
                Err(error) => self.fault(Some(record), error.message),
            },
            Err(error) => self.fault(Some(record), error.to_string()),
        }
        self.questions(dir, name);
    }

    /// The questions of one topic: every folder below it that holds
    /// `question.mdx`, at any depth. A folder on the way that holds neither
    /// file is a group.
    fn questions(&mut self, topic_dir: &str, topic: &str) {
        let mut found = Vec::new();
        self.below(topic, topic_dir, &[], &mut found);
        if found.is_empty() {
            self.fault(
                Some(topic_dir.into()),
                format!(
                    "topic `{topic}` has no questions. A question is a folder inside it that holds {QUESTION_FILE}"
                ),
            );
            return;
        }
        found.sort_by(|left, right| left.order.cmp(&right.order));
        let found: Vec<(Found, String)> = found
            .into_iter()
            .map(|question| {
                let file = format!("{}/{QUESTION_FILE}", question.dir);
                (question, file)
            })
            .collect();
        let mut stems = BTreeSet::new();
        for (question, file) in found {
            let id = format!("{topic}/{}", question.stem);
            if !valid_id(&question.stem) {
                self.fault(Some(file), format!("question name `{}` is not usable", question.stem));
                continue;
            }
            if !stems.insert(question.stem.clone()) {
                self.fault(Some(file), format!("question `{id}` is in two places"));
                continue;
            }
            let text = match fs::read_to_string(self.root.join(&file)) {
                Ok(text) => text,
                Err(error) => {
                    self.fault(Some(file), error.to_string());
                    continue;
                }
            };
            let read = read_question(&id, &text);
            let before = self.diagnostics.len();
            for message in read.problems {
                self.fault(Some(file.clone()), message);
            }
            let Some(mut record) = read.file else {
                continue;
            };
            record.file = file.clone();
            self.note_question(&record);
            let prompt = record.prompt.clone();
            self.check_references(&question.dir, &prompt, &file);
            let broken = self.diagnostics[before..]
                .iter()
                .any(|diagnostic| diagnostic.severity == Severity::Error);
            if !broken {
                self.files
                    .question_order
                    .entry(topic.to_string())
                    .or_default()
                    .push(id.clone());
                self.files.questions.insert(id, record);
            }
        }
    }

    /// Walk the folders below a topic, or below a group inside it, and
    /// collect the questions. `order` is the path from the topic so far.
    fn below(&mut self, topic: &str, dir: &str, order: &[(u32, String)], found: &mut Vec<Found>) {
        for path in entries(&self.root.join(dir)) {
            let Some(entry) = content_name(&path) else {
                continue;
            };
            if !path.is_dir() {
                continue;
            }
            let relative = format!("{dir}/{entry}");
            if path.join(TOPIC_FILE).is_file() {
                self.fault(
                    Some(format!("{relative}/{TOPIC_FILE}")),
                    format!("this topic is inside topic `{topic}`. A topic cannot contain another topic"),
                );
                continue;
            }
            let (number, name) = ordered_name(&entry);
            let mut order = order.to_vec();
            order.push((number.unwrap_or(u32::MAX), name.to_string()));
            if !path.join(QUESTION_FILE).is_file() {
                self.below(topic, &relative, &order, found);
                continue;
            }
            for inner in markers_inside(&path) {
                let inner = rel(self.root, &inner);
                self.fault(
                    Some(inner),
                    format!("this is inside the question at `{relative}`. A question cannot contain a topic or another question"),
                );
            }
            let stem = order
                .iter()
                .map(|(_, name)| name.as_str())
                .collect::<Vec<_>>()
                .join("/");
            found.push(Found {
                order,
                stem,
                dir: relative,
            });
        }
    }

    fn note_question(&mut self, question: &Question) {
        let path = Some(question.file.clone());
        match &question.check {
            Check::Exact { accept } => {
                let mut seen = BTreeSet::new();
                for item in accept {
                    if !seen.insert(item) {
                        self.warn(
                            path.clone(),
                            format!("question `{}` repeats accepted answer `{item}`", question.id),
                        );
                    }
                }
            }
            Check::Choice { choices, .. } => {
                let mut seen = BTreeSet::new();
                for choice in choices {
                    if !seen.insert(choice) {
                        self.fault(
                            path.clone(),
                            format!("question `{}` repeats choice `{choice}`", question.id),
                        );
                    }
                }
            }
            Check::Custom => {
                // The score has to come from a component, and a component is
                // either imported or written in the body. A body with neither
                // cannot report one.
                let imports = references(&question.prompt)
                    .iter()
                    .any(|reference| matches!(reference, Reference::Import(_)));
                if !imports && !question.prompt.contains("export ") {
                    self.fault(
                        path,
                        format!(
                            "question `{}` has a custom check and no component to report a score",
                            question.id
                        ),
                    );
                }
            }
            Check::SelfRate { .. } => {}
        }
    }

    /// Every import and local image in a body has to lead to a file in the
    /// course. `dir` is the directory of the file the body is in.
    fn check_references(&mut self, dir: &str, body: &str, file: &str) {
        for reference in references(body) {
            match reference {
                Reference::Import(specifier) => match import_target(&self.src, dir, &specifier) {
                    Ok(None) => {}
                    Ok(Some(path)) => {
                        if resolve(self.root, &path).is_none() {
                            self.fault(
                                Some(file.into()),
                                format!("import `{specifier}` is missing: no file at `{path}`"),
                            );
                        }
                    }
                    Err(message) => self.fault(Some(file.into()), message),
                },
                Reference::Image { address, described } => {
                    let found = link_target(&self.src, dir, &address).filter(|path| self.root.join(path).is_file());
                    if found.is_none() {
                        self.fault(Some(file.into()), format!("image `{address}` is missing"));
                    } else if !matches!(kind_of(&address), Some(FileKind::Media(media)) if media.starts_with("image/")) {
                        self.fault(
                            Some(file.into()),
                            format!(
                                "`{address}` is not an image. Import it and give it to a tag: `<audio controls src={{clip}} />`"
                            ),
                        );
                    } else if !described {
                        self.warn(
                            Some(file.into()),
                            format!("image `{address}` has no description. Write one between the square brackets"),
                        );
                    }
                }
                Reference::Source(address) => self.fault(
                    Some(file.into()),
                    format!("`src=\"{address}\"` is a plain path, which the app cannot follow. Import the file and write `src={{name}}`"),
                ),
            }
        }
    }

    fn check_graph(&mut self) {
        if self.files.topics.is_empty() {
            return;
        }
        // An edge to a topic whose header failed to parse is already reported.
        // An edge to a name that was never seen is a graph error, so it stays.
        let checkable = |other: &String| self.files.topics.contains_key(other) || !self.placed.contains_key(other);
        // A question's own `practice` names are checked here and reported at
        // the question's file. For a cycle they count as its topic's.
        let mut question_problems = Vec::new();
        let mut by_topic: BTreeMap<&String, Vec<String>> = BTreeMap::new();
        for (name, ids) in &self.files.question_order {
            for id in ids {
                let Some(question) = self.files.questions.get(id) else {
                    continue;
                };
                for earlier in &question.practice {
                    if earlier == name {
                        question_problems.push((
                            question.file.clone(),
                            format!("question `{id}` names its own topic in `practice`"),
                        ));
                    } else if !self.files.topics.contains_key(earlier) && !self.placed.contains_key(earlier) {
                        question_problems.push((
                            question.file.clone(),
                            format!("`practice` names `{earlier}`, which is not a topic of this course"),
                        ));
                    } else if self.files.topics.contains_key(earlier) {
                        by_topic.entry(name).or_default().push(earlier.clone());
                    }
                }
            }
        }
        let kept: Vec<(&String, Vec<String>, Vec<String>)> = self
            .files
            .topics
            .iter()
            .map(|(name, topic)| {
                let requires = topic.requires.iter().filter(|r| checkable(r)).cloned().collect();
                let mut practice: Vec<String> = topic.practice.iter().filter(|p| checkable(p)).cloned().collect();
                for earlier in by_topic.get(name).into_iter().flatten() {
                    if !practice.contains(earlier) {
                        practice.push(earlier.clone());
                    }
                }
                (name, requires, practice)
            })
            .collect();
        let edges: Vec<Edges<'_>> = kept
            .iter()
            .map(|(name, requires, practice)| Edges {
                name,
                requires,
                practice,
            })
            .collect();
        let problems = check_edges(&edges);
        let failed = !problems.is_empty() || !question_problems.is_empty();
        for (path, message) in question_problems {
            self.fault(Some(path), message);
        }
        if failed {
            for problem in problems {
                let path = match self.placed.get(&problem.topic) {
                    Some(dir) => format!("{dir}/{TOPIC_FILE}"),
                    None => self.src.clone(),
                };
                self.fault(Some(path), problem.message);
            }
            return;
        }
        // An answer here exercises a practised topic, which is only taught
        // first when `requires` says so. An edge off the prerequisite chain
        // may name a topic a study tool has not taught yet.
        let mut warnings = Vec::new();
        for (name, topic) in &self.files.topics {
            let questions: Vec<&crate::parse::Question> = self
                .files
                .question_order
                .get(name)
                .into_iter()
                .flatten()
                .filter_map(|id| self.files.questions.get(id))
                .collect();
            let direct = |earlier: &String| topic.requires.contains(earlier);
            // The usual edge is to a direct prerequisite, and needs no walk.
            if topic.practice.iter().all(direct) && questions.iter().all(|q| q.practice.iter().all(direct)) {
                continue;
            }
            let mut earlier_names = BTreeSet::new();
            let mut pending: Vec<&String> = topic.requires.iter().collect();
            while let Some(required) = pending.pop() {
                if earlier_names.insert(required)
                    && let Some(next) = self.files.topics.get(required)
                {
                    pending.extend(next.requires.iter());
                }
            }
            for earlier in &topic.practice {
                if self.files.topics.contains_key(earlier) && !earlier_names.contains(earlier) {
                    warnings.push((
                        format!("{}/{TOPIC_FILE}", topic.dir),
                        format!("`{name}` practices `{earlier}`, which is not one of its prerequisites"),
                    ));
                }
            }
            for question in &questions {
                for earlier in &question.practice {
                    if self.files.topics.contains_key(earlier) && !earlier_names.contains(earlier) {
                        warnings.push((
                            question.file.clone(),
                            format!(
                                "question `{}` practices `{earlier}`, which is not one of its topic's prerequisites",
                                question.id
                            ),
                        ));
                    }
                }
            }
        }
        for (path, message) in warnings {
            self.warn(Some(path), message);
        }
    }
}

/// The entries of one directory, sorted. A missing directory has none.
fn entries(dir: &Path) -> Vec<PathBuf> {
    let Ok(read) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = read.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    paths
}

/// The file name, when the entry is course content. A name that starts with
/// `.` is hidden. A name that starts with `_` is the author's own: a draft, a
/// snippet, or notes. Neither is a topic or a question.
fn content_name(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    (!name.starts_with('.') && !name.starts_with('_')).then(|| name.to_string())
}

/// The topic and question files below a question's folder, which should
/// not be there.
fn markers_inside(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending: Vec<PathBuf> = entries(dir);
    while let Some(path) = pending.pop() {
        if content_name(&path).is_none() || !path.is_dir() {
            continue;
        }
        for marker in [TOPIC_FILE, QUESTION_FILE] {
            if path.join(marker).is_file() {
                found.push(path.join(marker));
            }
        }
        pending.extend(entries(&path));
    }
    found.sort();
    found
}

fn rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Write a topic. `dir` is its folder under `src/`, as it is on disk.
    fn topic(root: &Path, dir: &str, header: &str, lesson: &str) {
        let dir = root.join("src").join(dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(TOPIC_FILE), format!("+++\n{header}+++\n\n{lesson}\n")).unwrap();
    }

    /// Write a question. `dir` is its folder under `src/`, as it is on disk.
    fn question(root: &Path, dir: &str, check: &str, prompt: &str) {
        let file = root.join(format!("src/{dir}/{QUESTION_FILE}"));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, format!("+++\n[check]\n{check}+++\n\n{prompt}\n")).unwrap();
    }

    const EXACT: &str = "kind = \"exact\"\naccept = [\"5\"]\n";

    fn course(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("parameter check-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join(MANIFEST),
            "[course]\nname = \"sums\"\ntitle = \"Sums\"\nformat = 5\n",
        )
        .unwrap();
        topic(&root, "early", "", "Add small numbers.");
        question(&root, "early/01", EXACT, "What is 2 + 3?");
        root
    }

    fn messages(report: &Report) -> Vec<&str> {
        report.diagnostics.iter().map(|d| d.message.as_str()).collect()
    }

    fn expect(root: &Path, expected: &[&str]) {
        let report = validate(root);
        let found = messages(&report);
        for wanted in expected {
            assert!(
                found.iter().any(|message| message.contains(wanted)),
                "{wanted}: {found:?}"
            );
        }
    }

    #[test]
    fn the_example_courses_are_clean() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        for name in ["equations", "intervals"] {
            let report = validate(&root.join(name));
            assert!(report.diagnostics.is_empty(), "{name}: {:?}", report.diagnostics);
        }
    }

    #[test]
    fn a_small_course_is_clean() {
        let root = course("clean");
        assert!(
            validate(&root).diagnostics.is_empty(),
            "{:?}",
            validate(&root).diagnostics
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn topics_and_questions_are_found_by_their_file_at_any_depth() {
        let root = course("nested");
        fs::remove_dir_all(root.join("src/early")).unwrap();
        topic(
            &root,
            "02-algebra/01-one-step",
            "requires = [\"arithmetic/integers\"]\n",
            "Undo it.",
        );
        topic(&root, "01-arithmetic/integers", "", "Add them.");
        question(&root, "02-algebra/01-one-step/02-second", EXACT, "Second?");
        question(&root, "02-algebra/01-one-step/01-first", EXACT, "First?");
        question(&root, "02-algebra/01-one-step/weigh-it", EXACT, "Weigh it.");
        // A folder with neither file is a group, under a topic as above one.
        question(&root, "02-algebra/01-one-step/03-harder/02-fractions", EXACT, "Halves?");
        question(
            &root,
            "02-algebra/01-one-step/03-harder/01-negatives",
            EXACT,
            "Below zero?",
        );
        question(&root, "01-arithmetic/integers/01", EXACT, "What is 2 + 3?");
        // Anything else is the author's: a snippet, a folder of pictures, notes.
        fs::write(
            root.join("src/02-algebra/01-one-step/worked.mdx"),
            "A worked example.\n",
        )
        .unwrap();
        fs::write(root.join("src/02-algebra/shared.mdx"), "For the group.\n").unwrap();
        fs::create_dir_all(root.join("src/02-algebra/01-one-step/weigh-it/pictures")).unwrap();
        fs::create_dir_all(root.join("src/02-algebra/01-one-step/pictures")).unwrap();
        fs::write(root.join("src/02-algebra/notes.txt"), "Plan.\n").unwrap();
        // A name that starts with `_` is a draft, and is not read.
        topic(&root, "02-algebra/_fractions", "requires = [\"nowhere\"]\n", "Not yet.");
        question(&root, "02-algebra/01-one-step/_draft", "kind = \"nothing\"\n", "Later.");

        let (files, diagnostics) = read(&root);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert_eq!(
            files.topics.keys().collect::<Vec<_>>(),
            vec!["algebra/one-step", "arithmetic/integers"]
        );
        let one_step = &files.topics["algebra/one-step"];
        assert_eq!(one_step.dir, "src/02-algebra/01-one-step");
        assert_eq!(one_step.order, vec![2, 1]);
        assert_eq!(files.topics["arithmetic/integers"].order, vec![1, u32::MAX]);
        // Numbered first, in number order, then by name.
        assert_eq!(
            files.question_order["algebra/one-step"],
            vec![
                "algebra/one-step/first",
                "algebra/one-step/second",
                "algebra/one-step/harder/negatives",
                "algebra/one-step/harder/fractions",
                "algebra/one-step/weigh-it"
            ]
        );
        assert_eq!(
            files.questions["algebra/one-step/harder/negatives"].file,
            "src/02-algebra/01-one-step/03-harder/01-negatives/question.mdx"
        );
        assert_eq!(
            files.questions["arithmetic/integers/01"].file,
            "src/01-arithmetic/integers/01/question.mdx"
        );
        let found = crate::Course::load(&root).0.unwrap().body_paths();
        assert_eq!(found.len(), 8);
        assert_eq!(found[0], "src/01-arithmetic/integers/01/question.mdx");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_topic_holds_no_topic_and_a_question_holds_no_question() {
        let root = course("places");
        topic(&root, "late", "", "Later.");
        question(&root, "late/01", EXACT, "Later?");
        topic(&root, "02-late", "", "Again.");
        question(&root, "02-late/01", EXACT, "Again?");
        topic(&root, "early/deeper", "", "Inside.");
        question(&root, "early/01-same", EXACT, "One.");
        question(&root, "early/02-same", EXACT, "Two.");
        question(&root, "early/outer/part/inner", EXACT, "Inside a question.");
        question(&root, "early/outer", EXACT, "Outer.");
        question(&root, "group/stray", EXACT, "No topic above.");
        question(&root, "early", EXACT, "In the folder of the topic itself.");
        expect(
            &root,
            &[
                "topic `late` is in two places",
                "A topic cannot contain another topic",
                "question `early/same` is in two places",
                "A question cannot contain a topic or another question",
                "this question is not in a topic",
                "A question is a folder of its own inside the topic",
            ],
        );
        // The question that holds another is still a question. The one inside is not.
        let (files, _) = read(&root);
        assert!(files.questions.contains_key("early/outer"));
        assert!(!files.questions.contains_key("early/outer/part/inner"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn one_pass_keeps_going_after_the_first_problem() {
        let root = course("many");
        question(
            &root,
            "early/02",
            "kind = \"choice\"\nchoices = [\"5\", \"5\"]\nanswer = \"5\"\naccept = [\"5\"]\n",
            "Which?",
        );
        fs::create_dir_all(root.join("src/empty")).unwrap();
        fs::write(root.join("src/empty/topic.mdx"), "Nothing to ask.\n").unwrap();
        expect(
            &root,
            &["does not use `accept`", "repeats choice", "`empty` has no questions"],
        );
        assert!(!validate(&root).ok());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_link_has_to_lead_to_a_course_file() {
        let root = course("links");
        fs::create_dir_all(root.join("src/components")).unwrap();
        fs::create_dir_all(root.join("src/media")).unwrap();
        fs::write(
            root.join("src/components/Ear.tsx"),
            "export default function Ear() { return null }\n",
        )
        .unwrap();
        fs::write(root.join("src/media/beads.svg"), "<svg/>\n").unwrap();
        fs::write(
            root.join("src/early/Abacus.tsx"),
            "export default function Abacus() { return null }\n",
        )
        .unwrap();
        fs::write(root.join("src/early/worked.mdx"), "Worked.\n").unwrap();
        fs::write(root.join("src/early/rods.svg"), "<svg/>\n").unwrap();
        fs::write(root.join("src/early/clip.mp3"), "").unwrap();
        topic(
            &root,
            "early",
            "",
            "import Abacus from \"./Abacus\"\nimport Ear from \"@course/components/Ear\"\nimport Worked from \"./worked.mdx\"\nimport { useAttempt } from \"parameter\"\nimport { useState } from \"react\"\n\nimport clip from \"./clip.mp3\"\n\n<Abacus />\n\n<audio controls src={clip} />\n\nA tag takes `src=\"a path\"` only in a code span.\n\n![Rods](rods.svg) ![Beads](@course/media/beads.svg)",
        );
        // A question reaches its topic's component with `..`.
        question(
            &root,
            "early/02",
            "kind = \"custom\"\n",
            "import Abacus from \"../Abacus\"\n\n<Abacus />",
        );
        assert!(
            validate(&root).diagnostics.is_empty(),
            "{:?}",
            validate(&root).diagnostics
        );

        topic(
            &root,
            "early",
            "",
            "import Gone from \"./Gone\"\nimport _ from \"lodash\"\nimport Up from \"../../../Up\"\n\n![Lost](./lost.svg) ![](rods.svg)\n\n![A fifth](clip.mp3)\n\n<video controls src=\"./film.mp4\" />",
        );
        question(&root, "early/02", "kind = \"custom\"\n", "Tap the right one.");
        expect(
            &root,
            &[
                "import `./Gone` is missing",
                "`lodash` is not something a course can import",
                "does not stay inside the course",
                "image `./lost.svg` is missing",
                "image `rods.svg` has no description",
                "`clip.mp3` is not an image",
                "`src=\"./film.mp4\"` is a plain path",
                "custom check and no component",
            ],
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_cycle_is_a_graph_error_and_a_broken_question_does_not_hide_it() {
        let root = course("cycle");
        topic(&root, "early", "requires = [\"late\"]\n", "Add small numbers.");
        topic(&root, "late", "requires = [\"early\"]\n", "Later.");
        question(&root, "late/01", EXACT, "Later?");
        question(&root, "early/bad id", EXACT, "No.");
        expect(&root, &["cycle", "not usable"]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn practice_off_the_prerequisite_chain_is_a_warning() {
        let root = course("practice");
        topic(&root, "late", "practice = [\"early\"]\n", "Later.");
        question(&root, "late/01", EXACT, "Later?");
        let report = validate(&root);
        assert!(report.ok());
        assert!(report.diagnostics.iter().any(|diagnostic| {
            diagnostic.severity == Severity::Warning && diagnostic.message.contains("not one of its prerequisites")
        }));
        topic(
            &root,
            "late",
            "requires = [\"early\"]\npractice = [\"early\"]\n",
            "Later.",
        );
        assert!(validate(&root).diagnostics.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_problem_in_the_manifest_is_reported_and_the_pass_goes_on() {
        let root = course("record");
        fs::write(root.join(MANIFEST), "[course]\ntitle = \"Sums\"\nformat = 5\n").unwrap();
        question(&root, "early/02", "kind = \"nothing\"\n", "Which?");
        let report = validate(&root);
        let manifest = report
            .diagnostics
            .iter()
            .find(|d| d.path.as_deref() == Some(MANIFEST))
            .unwrap();
        assert!(manifest.message.contains("no `name`"), "{manifest:?}");
        // The default source folder is still read, so its problems are found too.
        assert!(messages(&report).iter().any(|m| m.contains("check kind")), "{report:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_source_folder_is_the_one_the_manifest_names() {
        let root = course("source");
        fs::rename(root.join("src"), root.join("lessons")).unwrap();
        expect(&root, &["`src/` is missing"]);
        fs::write(
            root.join(MANIFEST),
            "[course]\nname = \"sums\"\ntitle = \"Sums\"\nformat = 5\nsrc = \"lessons\"\n",
        )
        .unwrap();
        let (files, diagnostics) = read(&root);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert_eq!(files.topics["early"].dir, "lessons/early");
        // A folder with no topic in it may have any name.
        fs::create_dir_all(root.join("lessons/My Pictures")).unwrap();
        assert!(validate(&root).diagnostics.is_empty());
        let _ = fs::remove_dir_all(&root);
    }
}
