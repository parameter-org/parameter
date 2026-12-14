//! `parameter.toml`: the manifest of a course. A folder with one is a course,
//! and its source is in `src/` beside it.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{Error, err};

/// The file that makes a folder a course.
pub const MANIFEST: &str = "parameter.toml";
/// The version of Parameter this crate is, and the newest a course may ask
/// for: the major and minor of the workspace's version, which is the one
/// version of the standard and its tools. A patch release changes tools only.
pub const VERSION: Version = Version {
    major: parse(env!("CARGO_PKG_VERSION_MAJOR")),
    minor: parse(env!("CARGO_PKG_VERSION_MINOR")),
};

/// A version of Parameter, as a course asks for it: `"0.1"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
}

impl Version {
    /// Read `"0.1"`: a major and a minor version, and nothing else.
    pub fn parse(text: &str) -> Option<Self> {
        let (major, minor) = text.split_once('.')?;
        let number = |part: &str| {
            let plain =
                !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()) && (part == "0" || !part.starts_with('0'));
            plain.then(|| part.parse().ok()).flatten()
        };
        Some(Self {
            major: number(major)?,
            minor: number(minor)?,
        })
    }

    /// Whether a tool at this version reads a course that asks for `asked`:
    /// the same major version, and no newer.
    pub fn reads(self, asked: Version) -> bool {
        asked.major == self.major && asked.minor <= self.minor
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

const fn parse(digits: &str) -> u64 {
    let bytes = digits.as_bytes();
    let mut value = 0;
    let mut at = 0;
    while at < bytes.len() {
        value = value * 10 + (bytes[at] - b'0') as u64;
        at += 1;
    }
    value
}
/// The folder, beside the manifest, that holds the course's source.
pub const SRC: &str = "src";

/// A course's manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseManifest {
    /// The course's module, which identifies it: the address it is fetched
    /// from, without a scheme, such as `github.com/someone/music`.
    pub module: String,
    pub title: String,
    pub description: String,
    /// The version of Parameter the course asks for: the oldest that reads it.
    pub parameter: Version,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestToml {
    module: String,
    title: String,
    parameter: String,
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
    let course: ManifestToml = toml::from_str(&text).map_err(|error| {
        let table = toml::from_str::<toml::Table>(&text).unwrap_or_default();
        let draft = table.get("course").and_then(toml::Value::as_table);
        if draft.is_some_and(|course| course.contains_key("format")) {
            // A course from before Parameter had one version says `format = 7`.
            err(format!(
                "{MANIFEST} has `format`, which a course had before Parameter had one version. Replace it with `parameter = \"{VERSION}\"`"
            ))
        } else if draft.is_some() {
            err(format!(
                "{MANIFEST} has a `[course]` table, which drafts of Parameter had. Remove the `[course]` line, so its keys are at the top of the file"
            ))
        } else if error.message().contains("missing field `module`") {
            err(format!(
                "{MANIFEST} has no `module`. It names the course by the address it is fetched from, without a scheme, such as `module = \"github.com/someone/music\"`"
            ))
        } else {
            err(format!("{MANIFEST} is not a course manifest: {}", error.message()))
        }
    })?;
    let module = course.module.trim().to_string();
    if let Some(problem) = module_problem(&module) {
        return Err(err(format!("`module = {:?}` {problem}", course.module)));
    }
    let title = course.title.trim().to_string();
    if title.is_empty() {
        return Err(err("`title` is blank"));
    }
    let Some(parameter) = Version::parse(course.parameter.trim()) else {
        return Err(err(format!(
            "`parameter = {:?}` is not a version of Parameter. It is a major and a minor version, such as `parameter = \"{VERSION}\"`",
            course.parameter
        )));
    };
    if parameter > VERSION {
        return Err(err(format!(
            "the course asks for Parameter {parameter}, and this is Parameter {VERSION}. A newer version reads it"
        )));
    }
    if !VERSION.reads(parameter) {
        return Err(err(format!(
            "the course is for Parameter {parameter}, and this is Parameter {VERSION}, which does not read it. The changelog says how to move a course to {VERSION}"
        )));
    }
    Ok(CourseManifest {
        module,
        title,
        description: course.description.unwrap_or_default().trim().to_string(),
        parameter,
    })
}

/// What is wrong with a module, if anything. A module is the address a course
/// is fetched from, without a scheme: not blank, with no spaces, and with no
/// `/` at either end.
fn module_problem(module: &str) -> Option<&'static str> {
    if module.is_empty() {
        Some("is blank")
    } else if module.contains("://") {
        Some("has a scheme. A module is the address without it, such as `github.com/someone/music`")
    } else if module.chars().any(char::is_whitespace) {
        Some("has a space in it")
    } else if module.starts_with('/') || module.ends_with('/') {
        Some("starts or ends with `/`")
    } else {
        None
    }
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

    #[test]
    fn a_version_is_a_major_and_a_minor() {
        assert_eq!(Version::parse("0.1"), Some(Version { major: 0, minor: 1 }));
        assert_eq!(Version::parse("12.30"), Some(Version { major: 12, minor: 30 }));
        for bad in ["0.1.0", "1", "v0.1", "0.01", "", ".1", "0.", "0.x"] {
            assert_eq!(Version::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_tool_reads_its_own_major_up_to_its_own_minor() {
        let tool = Version { major: 1, minor: 3 };
        assert!(tool.reads(Version { major: 1, minor: 0 }));
        assert!(tool.reads(Version { major: 1, minor: 3 }));
        assert!(!tool.reads(Version { major: 1, minor: 4 }));
        assert!(!tool.reads(Version { major: 0, minor: 9 }));
        assert!(!tool.reads(Version { major: 2, minor: 0 }));
    }

    #[test]
    fn the_version_is_the_workspace_version() {
        assert_eq!(
            format!("{VERSION}.{}", env!("CARGO_PKG_VERSION_PATCH")),
            env!("CARGO_PKG_VERSION")
        );
    }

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
    fn a_manifest_gives_the_title_and_the_version() {
        let root = folder("course");
        write(
            &root,
            "module = \"example.com/t\"\ntitle = \" Sums \"\nparameter = \"0.1\"\n",
        );
        let manifest = load_course(&root).unwrap();
        assert_eq!(manifest.module, "example.com/t");
        assert_eq!(manifest.title, "Sums");
        assert_eq!(manifest.parameter, Version { major: 0, minor: 1 });
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_bad_manifest_says_what_is_wrong() {
        let root = folder("bad");
        for (text, wanted) in [
            ("title = \"T\"\nparameter = \"0.1\"\n", "has no `module`"),
            (
                "module = \"example.com/t\"\nparameter = \"0.1\"\n",
                "missing field `title`",
            ),
            // A draft's table: say to remove it.
            (
                "[course]\nmodule = \"example.com/t\"\ntitle = \"T\"\nparameter = \"0.1\"\n",
                "Remove the `[course]` line",
            ),
            (
                "module = \"https://github.com/a/b\"\ntitle = \"T\"\nparameter = \"0.1\"\n",
                "has a scheme",
            ),
            ("module = \" \"\ntitle = \"T\"\nparameter = \"0.1\"\n", "is blank"),
            (
                "module = \"my course\"\ntitle = \"T\"\nparameter = \"0.1\"\n",
                "a space",
            ),
            (
                "module = \"example.com/t/\"\ntitle = \"T\"\nparameter = \"0.1\"\n",
                "ends with `/`",
            ),
            // A course is identified by its module, not by a name.
            (
                "module = \"example.com/t\"\nname = \"sums\"\ntitle = \"T\"\nparameter = \"0.1\"\n",
                "unknown field `name`",
            ),
            (
                "module = \"example.com/t\"\ntitle = \" \"\nparameter = \"0.1\"\n",
                "blank",
            ),
            (
                "module = \"example.com/t\"\ntitle = \"T\"\n",
                "missing field `parameter`",
            ),
            // The version before there was one version: say what it is now.
            (
                "[course]\ntitle = \"T\"\nformat = 7\n",
                "Replace it with `parameter = \"0.1\"`",
            ),
            (
                "module = \"example.com/t\"\ntitle = \"T\"\nparameter = \"0.1.0\"\n",
                "a major and a minor",
            ),
            (
                "module = \"example.com/t\"\ntitle = \"T\"\nparameter = \"99.0\"\n",
                "asks for Parameter 99.0",
            ),
            (
                "module = \"example.com/t\"\ntitle = \"T\"\nparameter = \"0.1\"\nauthors = [\"A\"]\n",
                "unknown field `authors`",
            ),
            (
                "module = \"example.com/t\"\ntitle = \"T\"\nparameter = \"0.1\"\nsrc = \"lessons\"\n",
                "unknown field `src`",
            ),
            (
                "module = \"example.com/t\"\ntitle = \"T\"\nparameter = 0.1\n",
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
            "module = \"example.com/t\"\ntitle = \"A\"\nparameter = \"0.1\"\n",
        );
        write(
            &root.join("courses/beta"),
            "module = \"example.com/t\"\ntitle = \"B\"\nparameter = \"0.1\"\n",
        );
        // A course inside a course's folder is not looked for, nor one in node_modules.
        write(
            &root.join("courses/alpha/src/inner"),
            "module = \"example.com/t\"\ntitle = \"I\"\nparameter = \"0.1\"\n",
        );
        write(
            &root.join("node_modules/x"),
            "module = \"example.com/t\"\ntitle = \"X\"\nparameter = \"0.1\"\n",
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
    }
}
