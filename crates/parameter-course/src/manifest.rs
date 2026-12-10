//! `parameter.toml`: the manifest of a course. A folder with one is a course,
//! and its source is in `src/` beside it.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{Error, err};

/// The file that makes a folder a course.
pub const MANIFEST: &str = "parameter.toml";
/// The version of the course format this crate reads.
pub const FORMAT: u64 = 7;
/// The folder, beside the manifest, that holds the course's source.
pub const SRC: &str = "src";

/// The `[course]` table of a course's manifest. A course is identified by
/// where it comes from, its [`crate::source`], and not by anything written in
/// the manifest, so that a fork needs no edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseManifest {
    pub title: String,
    pub description: String,
    /// The version of the course format the course is written in.
    pub format: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestToml {
    course: CourseToml,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CourseToml {
    title: String,
    format: u64,
    #[serde(default)]
    description: Option<String>,
}

/// Read the manifest of the course in `root`.
pub fn load_course(root: &Path) -> Result<CourseManifest, Error> {
    let path = root.join(MANIFEST);
    if !path.is_file() {
        return Err(err(format!("{MANIFEST} is missing")));
    }
    let text = fs::read_to_string(&path).map_err(|error| err(format!("{MANIFEST} could not be read: {error}")))?;
    let parsed: ManifestToml = toml::from_str(&text)
        .map_err(|error| err(format!("{MANIFEST} is not a course manifest: {}", error.message())))?;
    let course = parsed.course;
    let title = course.title.trim().to_string();
    if title.is_empty() {
        return Err(err("`title` is blank"));
    }
    if course.format != FORMAT {
        return Err(err(format!(
            "the course is in format {}, and this version of Parameter reads format {FORMAT}",
            course.format
        )));
    }
    Ok(CourseManifest {
        title,
        description: course.description.unwrap_or_default().trim().to_string(),
        format: course.format,
    })
}

/// The course that `start` is in: the nearest folder at or above it with a
/// `parameter.toml`, the way Cargo finds `Cargo.toml`.
pub fn find_course(start: &Path) -> Option<PathBuf> {
    let start = fs::canonicalize(start).ok()?;
    start
        .ancestors()
        .find(|dir| dir.join(MANIFEST).is_file())
        .map(Path::to_path_buf)
}

/// Every course in or below `dir`, in path order. A course's own folder is
/// not searched for more, and neither is a hidden folder or `node_modules`.
pub fn find_courses(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let Ok(dir) = fs::canonicalize(dir) else {
        return found;
    };
    let mut pending = vec![dir];
    while let Some(dir) = pending.pop() {
        if dir.join(MANIFEST).is_file() {
            found.push(dir);
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if entry.path().is_dir() && !name.starts_with('.') && name != "node_modules" {
                pending.push(entry.path());
            }
        }
    }
    found.sort();
    found
}

/// One part of a name: lowercase ASCII letters, digits, and `-`, not
/// starting or ending with `-`.
pub fn valid_part(part: &str) -> bool {
    !part.is_empty()
        && !part.starts_with('-')
        && !part.ends_with('-')
        && part
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("parameter-manifest-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn write(dir: &Path, text: &str) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join(MANIFEST), text).unwrap();
    }

    #[test]
    fn a_manifest_gives_the_title_and_the_format() {
        let root = folder("course");
        write(&root, "[course]\ntitle = \" Sums \"\nformat = 7\n");
        let manifest = load_course(&root).unwrap();
        assert_eq!(manifest.title, "Sums");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_bad_manifest_says_what_is_wrong() {
        let root = folder("bad");
        for (text, wanted) in [
            ("format = 7\n", "unknown field `format`"),
            ("[course]\nformat = 7\n", "missing field `title`"),
            // A course is identified by where it comes from, not by a name in the file.
            (
                "[course]\nname = \"sums\"\ntitle = \"T\"\nformat = 7\n",
                "unknown field `name`",
            ),
            ("[course]\ntitle = \" \"\nformat = 7\n", "blank"),
            ("[course]\ntitle = \"T\"\n", "missing field `format`"),
            ("[course]\ntitle = \"T\"\nformat = 6\n", "format 6"),
            (
                "[course]\ntitle = \"T\"\nformat = 7\nauthors = [\"A\"]\n",
                "unknown field `authors`",
            ),
            (
                "[course]\ntitle = \"T\"\nformat = 7\nsrc = \"lessons\"\n",
                "unknown field `src`",
            ),
            ("[course]\ntitle = \"T\"\nformat = \"6\"\n", "invalid type"),
            ("[workspace]\nmembers = []\n", "unknown field `workspace`"),
        ] {
            write(&root, text);
            let message = load_course(&root).unwrap_err().message;
            assert!(message.contains(wanted), "{text}: {message}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_course_is_found_above_and_courses_below() {
        let root = folder("find");
        write(&root.join("courses/alpha"), "[course]\ntitle = \"A\"\nformat = 7\n");
        write(&root.join("courses/beta"), "[course]\ntitle = \"B\"\nformat = 7\n");
        // A course inside a course's folder is not looked for, nor one in node_modules.
        write(
            &root.join("courses/alpha/src/inner"),
            "[course]\ntitle = \"I\"\nformat = 7\n",
        );
        write(&root.join("node_modules/x"), "[course]\ntitle = \"X\"\nformat = 7\n");
        fs::create_dir_all(root.join("courses/alpha/src/deep")).unwrap();
        let alpha = fs::canonicalize(root.join("courses/alpha")).unwrap();
        assert_eq!(find_course(&root.join("courses/alpha/src/deep")), Some(alpha.clone()));
        assert_eq!(find_course(&root), None);
        let found = find_courses(&root);
        assert_eq!(found, vec![alpha, fs::canonicalize(root.join("courses/beta")).unwrap()]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_name_part_is_lowercase_letters_digits_and_hyphens() {
        assert!(valid_part("two-step") && valid_part("01"));
        assert!(!valid_part("Two") && !valid_part("two_step") && !valid_part("-a") && !valid_part(""));
    }
}
