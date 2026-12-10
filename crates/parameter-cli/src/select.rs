//! Which courses a command works on.

use std::path::{Path, PathBuf};

use parameter_course::{Project, load_course};

use crate::{Failure, Select};

/// The folders of the courses to work on, from `path` and the flags.
pub fn courses(path: &Path, select: &Select) -> Result<Vec<PathBuf>, Failure> {
    let project = Project::discover(path)?;
    if !select.courses.is_empty() {
        let workspace = project
            .workspace
            .ok_or("`--course` picks a course in a workspace, and this folder is not in one")?;
        let mut chosen = Vec::new();
        for wanted in &select.courses {
            let matches: Vec<&PathBuf> = workspace
                .members
                .iter()
                .filter(|dir| {
                    load_course(dir).is_ok_and(|course| course.name == *wanted || course.short_name() == wanted)
                })
                .collect();
            match matches.as_slice() {
                [one] => chosen.push((*one).clone()),
                [] => {
                    return Err(Failure(format!(
                        "no course in the workspace at {} is called `{wanted}`. `parameter list` shows them",
                        crate::report::shown(&workspace.root).display()
                    )));
                }
                _ => {
                    return Err(Failure(format!(
                        "more than one course in the workspace is called `{wanted}`. Give the whole name, with its owner"
                    )));
                }
            }
        }
        chosen.dedup();
        return Ok(chosen);
    }
    match (project.course, project.workspace) {
        (Some(course), _) if !select.workspace => Ok(vec![course]),
        (_, Some(workspace)) => {
            if workspace.members.is_empty() {
                return Err(Failure(format!(
                    "the workspace at {} has no courses. Its `members` name none",
                    crate::report::shown(&workspace.root).display()
                )));
            }
            Ok(workspace.members)
        }
        (Some(_), None) => Err(Failure(
            "`--workspace` takes every course in a workspace, and this course is not in one".into(),
        )),
        (None, None) => unreachable!("discover finds a course or a workspace"),
    }
}
