//! Paths inside a course folder.
//!
//! Every path here is relative to the course root and uses `/`. A course file
//! links to another file the ordinary way: a relative path from the file it
//! is written in, with `..` to go up. `@course/` is the course root, for a
//! link that should not depend on where the linking file sits. The two bare
//! names are the modules the app provides, `anneal` and `react`. Nothing
//! reaches outside the course, and nothing reaches into a hidden directory.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::error::{Error, err};
use crate::parse::{APP_MODULES, COURSE_PREFIX, SOURCE_EXTENSIONS};

/// One file of a course, for the app to build or show.
#[derive(Debug, Clone, Serialize)]
pub struct CourseFileBody {
    /// The file that was read, with its extension.
    pub path: String,
    pub bytes: Vec<u8>,
}

/// A path with `.` and `..` resolved. `None` when it is absolute, climbs out
/// of the course, uses a backslash, or enters a hidden directory such as
/// `.anneal`.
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
            "`{specifier}` is not something a course can import. Import a file by a relative path (`./name`, `../name`), from the course root (`{COURSE_PREFIX}components/name`), or one of `anneal` and `react`"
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

/// Read one course file for the app. The path is checked the same way a link
/// is, so the app cannot be asked for a file outside the course.
pub fn course_file(root: &Path, path: &str) -> Result<CourseFileBody, Error> {
    let wanted = clean(path).ok_or_else(|| err(format!("`{path}` is not a path in the course")))?;
    let found =
        resolve(root, &wanted).ok_or_else(|| err(format!("`{wanted}` is not in the course")))?;
    let bytes = fs::read(root.join(&found)).map_err(|error| err(error.to_string()))?;
    Ok(CourseFileBody { path: found, bytes })
}

/// A value that changes when any file of the course changes. The app keeps a
/// built course under this value, so a course is built once per edit.
pub fn fingerprint(root: &Path) -> Result<String, Error> {
    let mut files = BTreeMap::new();
    collect(root, "", &mut files)?;
    // FNV-1a, 64 bit. It only has to tell two versions of one course apart.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for (path, bytes) in &files {
        feed(path.as_bytes());
        feed(&[0]);
        feed(&(bytes.len() as u64).to_le_bytes());
        feed(bytes);
    }
    Ok(format!("{hash:016x}"))
}

fn collect(root: &Path, dir: &str, files: &mut BTreeMap<String, Vec<u8>>) -> Result<(), Error> {
    let here = if dir.is_empty() {
        root.to_path_buf()
    } else {
        root.join(dir)
    };
    for entry in fs::read_dir(&here).map_err(|error| err(error.to_string()))? {
        let path = entry.map_err(|error| err(error.to_string()))?.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let relative = if dir.is_empty() {
            name.to_string()
        } else {
            format!("{dir}/{name}")
        };
        if path.is_dir() {
            collect(root, &relative, files)?;
        } else {
            files.insert(
                relative,
                fs::read(&path).map_err(|error| err(error.to_string()))?,
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_stays_inside_the_course() {
        assert_eq!(
            clean("topics/./fifth/Tuner").as_deref(),
            Some("topics/fifth/Tuner")
        );
        assert_eq!(
            clean("topics/fifth/questions/../Tuner").as_deref(),
            Some("topics/fifth/Tuner")
        );
        assert_eq!(clean("topics/../../secret"), None);
        assert_eq!(clean("/etc/passwd"), None);
        assert_eq!(clean(".anneal/attempts.jsonl"), None);
        assert_eq!(clean("topics/../.anneal/attempts.jsonl"), None);
        assert_eq!(clean(""), None);
    }

    #[test]
    fn a_link_is_relative_or_from_the_course_root() {
        let questions = "topics/fifth/questions";
        assert_eq!(import_target(questions, "anneal"), Ok(None));
        assert_eq!(import_target(questions, "react"), Ok(None));
        assert_eq!(
            import_target(questions, "./Ear"),
            Ok(Some("topics/fifth/questions/Ear".to_string()))
        );
        assert_eq!(
            import_target(questions, "../Tuner"),
            Ok(Some("topics/fifth/Tuner".to_string()))
        );
        assert_eq!(
            import_target(questions, "@course/components/Listen"),
            Ok(Some("components/Listen".to_string()))
        );
        assert!(import_target(questions, "lodash").is_err());
        assert!(import_target(questions, "../../../../outside").is_err());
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
