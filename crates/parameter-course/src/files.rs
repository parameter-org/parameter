//! Paths inside a course folder.
//!
//! Every path here is relative to the course root and uses `/`. A course file
//! links to another file the ordinary way: a relative path from the file it
//! is written in, with `..` to go up. `@course/` is the course root, for a
//! link that should not depend on where the linking file sits. The two bare
//! names are the modules the app provides, `parameter` and `react`. Nothing
//! reaches outside the course, and nothing reaches into a hidden directory.

use std::path::{Path, PathBuf};

use crate::error::{Error, err};
use crate::parse::{APP_MODULES, COURSE_PREFIX, SOURCE_EXTENSIONS};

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
/// any extension is found. `@course/` starts at the course root. Anything
/// else is relative to `from_dir`.
pub fn link_target(from_dir: &str, link: &str) -> Option<String> {
    match link.strip_prefix(COURSE_PREFIX) {
        Some(rest) => clean(rest),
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
        return Err(format!(
            "`{specifier}` is not something a course can import. Import a file by a relative path (`./name`, `../name`), from the course root (`{COURSE_PREFIX}components/name`), or one of `parameter` and `react`"
        ));
    }
    link_target(from_dir, specifier)
        .map(Some)
        .ok_or_else(|| format!("import `{specifier}` does not stay inside the course"))
}

/// The file a link names: the path itself, or the path with the first source
/// extension that exists.
pub fn resolve(root: &Path, path: &str) -> Option<String> {
    if root.join(path).is_file() {
        return Some(path.to_string());
    }
    SOURCE_EXTENSIONS
        .iter()
        .map(|extension| format!("{path}.{extension}"))
        .find(|candidate| root.join(candidate).is_file())
}

/// Where one course file is on disk, for the app to serve. The path is
/// checked the same way a link is, so the app cannot be asked for a file
/// outside the course.
pub fn course_path(root: &Path, path: &str) -> Result<PathBuf, Error> {
    let wanted = clean(path).ok_or_else(|| err(format!("`{path}` is not a path in the course")))?;
    let found = resolve(root, &wanted).ok_or_else(|| err(format!("`{wanted}` is not in the course")))?;
    Ok(root.join(found))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_stays_inside_the_course() {
        assert_eq!(clean("topics/./fifth/Tuner").as_deref(), Some("topics/fifth/Tuner"));
        assert_eq!(
            clean("topics/fifth/by-ear/../Tuner").as_deref(),
            Some("topics/fifth/Tuner")
        );
        assert_eq!(clean("topics/../../secret"), None);
        assert_eq!(clean("/etc/passwd"), None);
        assert_eq!(clean(".parameter/attempts.jsonl"), None);
        assert_eq!(clean("topics/../.parameter/attempts.jsonl"), None);
        assert_eq!(clean(""), None);
    }

    #[test]
    fn a_link_is_relative_or_from_the_course_root() {
        let question = "topics/fifth/by-ear";
        assert_eq!(import_target(question, "parameter"), Ok(None));
        assert_eq!(import_target(question, "react"), Ok(None));
        assert_eq!(
            import_target(question, "./Ear"),
            Ok(Some("topics/fifth/by-ear/Ear".to_string()))
        );
        assert_eq!(
            import_target(question, "../Tuner"),
            Ok(Some("topics/fifth/Tuner".to_string()))
        );
        assert_eq!(
            import_target(question, "@course/components/Listen"),
            Ok(Some("components/Listen".to_string()))
        );
        assert!(import_target(question, "lodash").is_err());
        assert!(import_target(question, "../../../../outside").is_err());
        assert_eq!(
            link_target("topics/fifth", "string.svg").as_deref(),
            Some("topics/fifth/string.svg")
        );
        assert_eq!(
            link_target("topics/fifth", "@course/media/scale.mp3").as_deref(),
            Some("media/scale.mp3")
        );
    }
}
