//! Which courses a command works on: the course the folder is in, or else
//! every course below the folder. `--course` keeps the ones with that name.

use std::path::{Path, PathBuf};

use parameter_course::{MANIFEST, find_course, find_courses, load_course};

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
            .filter(|dir| load_course(dir).is_ok_and(|course| course.name == *wanted || course.short_name() == wanted))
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
                    "more than one course here is called `{wanted}`. Give the whole name, with its owner"
                )));
            }
        }
    }
    chosen.dedup();
    Ok(chosen)
}
