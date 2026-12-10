//! Which courses a command works on: the course the folder is in, or else
//! every course below the folder. `--course` keeps the ones whose folder has
//! that name, or whose source it is.

use std::path::{Path, PathBuf};

use parameter_course::{MANIFEST, find_course, find_courses, source};

use crate::report::shown;
use crate::{Failure, Select};

/// The folders of the courses to work on, from `path` and the flags.
pub fn courses(path: &Path, select: &Select) -> Result<Vec<PathBuf>, Failure> {
    let found = match find_course(path) {
        Some(course) => vec![course],
        None => find_courses(path),
    };
    if found.is_empty() {
        return Err(Failure(format!(
            "there is no {MANIFEST} in {} or any folder above or below it. Run `parameter new <name>` to start a course, or `parameter init` to make this folder one",
            shown(path).display()
        )));
    }
    if select.courses.is_empty() {
        return Ok(found);
    }
    let mut chosen = Vec::new();
    for wanted in &select.courses {
        let matches: Vec<&PathBuf> = found
            .iter()
            .filter(|dir| folder_name(dir) == *wanted || source(dir) == *wanted)
            .collect();
        match matches.as_slice() {
            [one] => chosen.push((*one).clone()),
            [] => {
                return Err(Failure(format!(
                    "no course here is called `{wanted}`. `parameter list` shows the courses"
                )));
            }
            _ => {
                return Err(Failure(format!(
                    "more than one course here has a folder called `{wanted}`. Give its whole source, which `parameter list --format json` shows"
                )));
            }
        }
    }
    chosen.dedup();
    Ok(chosen)
}

/// The name of a course's folder: how a command refers to it.
pub fn folder_name(dir: &Path) -> String {
    std::fs::canonicalize(dir)
        .unwrap_or_else(|_| dir.to_path_buf())
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default()
}
