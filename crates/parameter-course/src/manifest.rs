//! `parameter.toml`: the manifest of a course. A folder with one is a course,
//! and its source is in `src/` beside it.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{Error, err};

/// The file that makes a folder a course.
pub const MANIFEST: &str = "parameter.toml";
/// The version of the course format this crate reads.
pub const FORMAT: u64 = 6;
/// The folder, beside the manifest, that holds the course's source.
pub const SRC: &str = "src";

/// The `[course]` table of a course's manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseManifest {
    /// The course's name: `course`, or `owner/course`. Tools refer to a
    /// course by it, and it stays the same wherever the folder is.
    pub name: String,
    pub title: String,
    pub description: String,
    /// The version of the course format the course is written in.
    pub format: u64,
    pub authors: Vec<String>,
    /// The licence of the course's content, ideally an SPDX identifier.
    pub license: Option<String>,
    pub repository: Option<String>,
}

impl CourseManifest {
    /// The part of the name after the owner: `intervals` for
    /// `someone/intervals`.
    pub fn short_name(&self) -> &str {
        self.name.rsplit('/').next().unwrap_or(&self.name)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestToml {
    course: CourseToml,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CourseToml {
    name: String,
    title: String,
    format: u64,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    authors: Vec<String>,
    #[serde(default)]
    license: Option<String>,
    #[serde(default)]
    repository: Option<String>,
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
    if !valid_name(&course.name) {
        return Err(err(format!(
            "`name` is `{}`. A name is lowercase letters, digits, and `-`, with an optional owner and a `/` in front, as in `someone/intervals`",
            course.name
        )));
    }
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
    let optional = |value: Option<String>| {
        value
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty())
    };
    Ok(CourseManifest {
        name: course.name,
        title,
        description: course.description.unwrap_or_default().trim().to_string(),
        format: course.format,
        authors: course.authors,
        license: optional(course.license),
        repository: optional(course.repository),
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

/// A course's name: `course` or `owner/course`.
pub fn valid_name(name: &str) -> bool {
    let parts: Vec<&str> = name.split('/').collect();
    parts.len() <= 2 && parts.iter().all(|part| valid_part(part))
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
    fn a_manifest_names_the_course() {
        let root = folder("course");
        write(
            &root,
            "[course]\nname = \"someone/sums\"\ntitle = \" Sums \"\nformat = 6\n",
        );
        let manifest = load_course(&root).unwrap();
        assert_eq!(manifest.name, "someone/sums");
        assert_eq!(manifest.short_name(), "sums");
        assert_eq!(manifest.title, "Sums");
        assert!(manifest.authors.is_empty() && manifest.license.is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_bad_manifest_says_what_is_wrong() {
        let root = folder("bad");
        for (text, wanted) in [
            ("format = 6\n", "unknown field `format`"),
            ("[course]\ntitle = \"T\"\nformat = 6\n", "missing field `name`"),
            ("[course]\nname = \"Sums\"\ntitle = \"T\"\nformat = 6\n", "lowercase"),
            ("[course]\nname = \"a/b/c\"\ntitle = \"T\"\nformat = 6\n", "lowercase"),
            ("[course]\nname = \"sums\"\ntitle = \" \"\nformat = 6\n", "blank"),
            ("[course]\nname = \"sums\"\ntitle = \"T\"\n", "missing field `format`"),
            ("[course]\nname = \"sums\"\ntitle = \"T\"\nformat = 5\n", "format 5"),
            (
                "[course]\nname = \"sums\"\ntitle = \"T\"\nformat = 6\nsrc = \"lessons\"\n",
                "unknown field `src`",
            ),
            (
                "[course]\nname = \"sums\"\ntitle = \"T\"\nformat = \"6\"\n",
                "invalid type",
            ),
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
        write(
            &root.join("courses/alpha"),
            "[course]\nname = \"alpha\"\ntitle = \"A\"\nformat = 6\n",
        );
        write(
            &root.join("courses/beta"),
            "[course]\nname = \"beta\"\ntitle = \"B\"\nformat = 6\n",
        );
        // A course inside a course's folder is not looked for, nor one in node_modules.
        write(
            &root.join("courses/alpha/src/inner"),
            "[course]\nname = \"inner\"\ntitle = \"I\"\nformat = 6\n",
        );
        write(
            &root.join("node_modules/x"),
            "[course]\nname = \"x\"\ntitle = \"X\"\nformat = 6\n",
        );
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
        assert!(valid_name("someone/intervals") && !valid_name("a/b/c"));
    }
}
