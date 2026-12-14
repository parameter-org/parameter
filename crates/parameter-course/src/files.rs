//! Paths inside a course folder.
//!
//! Every path here is relative to the course root and uses `/`. A course file
//! links to another file the ordinary way: a relative path from the file it
//! is written in, with `..` to go up. `@/` is the course's source
//! folder, `src/`, for a link that should not depend on where the linking
//! file sits. The two bare
//! names are the modules the app provides, `parameter` and `react`. Nothing
//! reaches outside the course, and nothing reaches into a hidden directory.

use std::path::{Path, PathBuf};

use crate::error::{Error, err};
use crate::manifest::SRC;
use crate::parse::{APP_MODULES, COURSE_PREFIX, JSX_RUNTIME};

/// A path with `.` and `..` resolved. `None` when it is absolute, climbs out
/// of the course, uses a backslash, or enters a hidden directory such as
/// `.parameter`.
pub fn clean(path: &str) -> Option<String> {
    if path.starts_with('/') || path.contains('\\') {
        return None;
    }
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            hidden if hidden.starts_with('.') => return None,
            other => parts.push(other),
        }
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// Where a link written in a file in `from_dir` leads: a course path, before
/// any extension is found. `@/` starts at `src/`. Anything else is
/// relative to `from_dir`.
pub fn link_target(from_dir: &str, link: &str) -> Option<String> {
    match link.strip_prefix(COURSE_PREFIX) {
        Some(rest) => clean(&format!("{SRC}/{rest}")),
        None => clean(&format!("{from_dir}/{link}")),
    }
}

/// Where an import leads. `Ok(None)` is a module the app provides.
/// `Ok(Some(path))` is a course file, before its extension is found.
pub fn import_target(from_dir: &str, specifier: &str) -> Result<Option<String>, String> {
    if APP_MODULES.contains(&specifier) {
        return Ok(None);
    }
    let relative = specifier.starts_with("./") || specifier.starts_with("../");
    if !relative && !specifier.starts_with(COURSE_PREFIX) {
        if let Some(rest) = specifier.strip_prefix("@course/") {
            return Err(format!(
                "`@course/` is now `{COURSE_PREFIX}`: import `{COURSE_PREFIX}{rest}`"
            ));
        }
        return Err(format!(
            "`{specifier}` is not something a course can import. Import a file by a relative path (`./name`, `../name`), from the course root (`{COURSE_PREFIX}components/name`), or one of `parameter` and `react`"
        ));
    }
    link_target(from_dir, specifier)
        .map(Some)
        .ok_or_else(|| format!("import `{specifier}` does not stay inside the course"))
}

/// The file a link names: the path itself, when a file is there. A link
/// names a file with its extension, as a browser does.
pub fn resolve(root: &Path, path: &str) -> Option<String> {
    root.join(path).is_file().then(|| path.to_string())
}

/// Why a link leads nowhere, with a hint when the file is there under an
/// extension the link left out.
pub fn missing(root: &Path, specifier: &str, path: &str) -> String {
    let with = ["tsx", "ts", "jsx", "js", "mdx"]
        .iter()
        .find(|extension| root.join(format!("{path}.{extension}")).is_file());
    match with {
        Some(extension) => format!(
            "import `{specifier}` names no file. An import names the file with its extension: `{specifier}.{extension}`"
        ),
        None => format!("import `{specifier}` is missing: no file at `{path}`"),
    }
}

/// Where one course file is on disk, for the app to serve. The path is
/// checked the same way a link is, so the app cannot be asked for a file
/// outside the course.
pub fn course_path(root: &Path, path: &str) -> Result<PathBuf, Error> {
    let wanted = clean(path).ok_or_else(|| err(format!("`{path}` is not a path in the course")))?;
    let found = resolve(root, &wanted).ok_or_else(|| err(format!("`{wanted}` is not in the course")))?;
    Ok(root.join(found))
}

/// What a course file is, by its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// A lesson, a prompt, or a snippet.
    Mdx,
    /// A component or a helper: `.tsx`, `.ts`, `.jsx`, `.js`.
    Script,
    /// An image, a sound, or a video, with its media type.
    Media(&'static str),
    /// A stylesheet, `.css`.
    Style,
    /// Data, `.json`.
    Data,
}

pub fn kind_of(path: &str) -> Option<FileKind> {
    let extension = path.rsplit_once('.')?.1.to_ascii_lowercase();
    match extension.as_str() {
        "mdx" => Some(FileKind::Mdx),
        "tsx" | "ts" | "jsx" | "js" => Some(FileKind::Script),
        "css" => Some(FileKind::Style),
        "json" => Some(FileKind::Data),
        _ => {
            let media = mime_guess::from_ext(&extension).first_raw()?;
            ["image/", "audio/", "video/"]
                .iter()
                .any(|family| media.starts_with(family))
                .then_some(FileKind::Media(media))
        }
    }
}

/// What an import in a course file leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Import {
    /// A module the app provides: `parameter`, `react`, or `react/jsx-runtime`.
    App(String),
    /// A course file, by its path from the course root, with its extension.
    File(String),
}

/// Follow an import the way the course rules say. `root` is the course folder.
/// `importer` is the course path of the file the import is written in. A file that is not there, a link
/// that leaves the course, and anything that is not a course file or an app
/// module is an error that names the import.
pub fn resolve_import(root: &Path, importer: &str, specifier: &str) -> Result<Import, String> {
    if APP_MODULES.contains(&specifier) || specifier == JSX_RUNTIME {
        return Ok(Import::App(specifier.to_string()));
    }
    let dir = importer.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");
    let target = import_target(dir, specifier)?.ok_or_else(|| format!("import `{specifier}` cannot be followed"))?;
    resolve(root, &target)
        .map(Import::File)
        .ok_or_else(|| missing(root, specifier, &target))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_known_by_its_extension() {
        assert_eq!(kind_of("a/b.MDX"), Some(FileKind::Mdx));
        assert_eq!(kind_of("a/b.ts"), Some(FileKind::Script));
        assert_eq!(kind_of("a/scale.svg"), Some(FileKind::Media("image/svg+xml")));
        assert!(matches!(kind_of("a/note.mp3"), Some(FileKind::Media(media)) if media.starts_with("audio/")));
        assert!(matches!(kind_of("a/clip.mp4"), Some(FileKind::Media("video/mp4"))));
        assert_eq!(kind_of("a/data.json"), Some(FileKind::Data));
        assert_eq!(kind_of("a/Chart.css"), Some(FileKind::Style));
        assert_eq!(kind_of("a/notes.txt"), None);
        assert_eq!(kind_of("a/plain"), None);
    }

    #[test]
    fn a_path_stays_inside_the_course() {
        assert_eq!(clean("src/./fifth/Tuner").as_deref(), Some("src/fifth/Tuner"));
        assert_eq!(clean("src/fifth/by-ear/../Tuner").as_deref(), Some("src/fifth/Tuner"));
        assert_eq!(clean("src/../../secret"), None);
        assert_eq!(clean("/etc/passwd"), None);
        assert_eq!(clean(".parameter/attempts.jsonl"), None);
        assert_eq!(clean("src/../.parameter/attempts.jsonl"), None);
        assert_eq!(clean(""), None);
    }

    #[test]
    fn a_link_is_relative_or_from_the_source_folder() {
        let question = "src/fifth/by-ear";
        assert_eq!(import_target(question, "parameter"), Ok(None));
        assert_eq!(import_target(question, "react"), Ok(None));
        assert_eq!(
            import_target(question, "./Ear"),
            Ok(Some("src/fifth/by-ear/Ear".to_string()))
        );
        assert_eq!(
            import_target(question, "../Tuner"),
            Ok(Some("src/fifth/Tuner".to_string()))
        );
        // `@/` is the source folder.
        assert_eq!(
            import_target(question, "@/components/Listen"),
            Ok(Some("src/components/Listen".to_string()))
        );
        assert!(import_target(question, "lodash").is_err());
        assert!(
            import_target(question, "@course/components/Listen.tsx")
                .unwrap_err()
                .contains("import `@/components/Listen.tsx`")
        );
        assert!(import_target(question, "@scope/package").is_err());
        assert!(import_target(question, "../../../../outside").is_err());
        assert_eq!(
            link_target("src/fifth", "string.svg").as_deref(),
            Some("src/fifth/string.svg")
        );
        assert_eq!(
            link_target("src/fifth", "@/media/scale.mp3").as_deref(),
            Some("src/media/scale.mp3")
        );
    }
}
