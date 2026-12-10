//! The MDX files of a course: every lesson and prompt in it, and every other
//! `.mdx` file, which is a snippet a body can import.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::error::{Error, err};
use crate::validate::CourseBody;

/// The lessons and prompts in `paths`, and every other `.mdx` file in the
/// source folder `src`, which is a snippet. Each is the whole file, header
/// included, so that a line number from the MDX compiler is a line of the
/// file. Only the source folder is read: a course root also holds
/// `node_modules/` and `dist/`, which are not the course.
pub(crate) fn sources(root: &Path, src: &str, mut paths: BTreeSet<String>) -> Result<Vec<CourseBody>, Error> {
    let mut found = Vec::new();
    walk(root, src, &mut found)?;
    for path in found {
        // A topic or question file that is not in the course is a draft.
        if !path.ends_with(TOPIC_SUFFIX) && !path.ends_with(QUESTION_SUFFIX) {
            paths.insert(path);
        }
    }
    paths
        .into_iter()
        .map(|path| {
            let source = fs::read_to_string(root.join(&path))
                .map_err(|error| err(format!("`{path}` could not be read: {error}")))?;
            Ok(CourseBody { path, source })
        })
        .collect()
}

const TOPIC_SUFFIX: &str = "/topic.mdx";
const QUESTION_SUFFIX: &str = "/question.mdx";

fn walk(root: &Path, dir: &str, found: &mut Vec<String>) -> Result<(), Error> {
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
            walk(root, &relative, found)?;
        } else if name.ends_with(".mdx") {
            found.push(relative);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    fn equations() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/equations")
    }

    #[test]
    fn every_mdx_file_in_the_course_is_listed_and_a_draft_is_not() {
        let course = crate::Course::load(&equations()).0.unwrap();
        let sources = course.mdx_sources().unwrap();
        let paths: Vec<&str> = sources.iter().map(|body| body.path.as_str()).collect();
        assert!(paths.contains(&"src/snippets/both-sides.mdx"), "{paths:?}");
        assert!(paths.contains(&"src/02-solving/01-one-step/topic.mdx"));
        assert!(paths.contains(&"src/01-foundations/02-equality/04-keep-it-level/question.mdx"));
        assert!(!paths.iter().any(|path| path.contains("_inequalities")), "{paths:?}");
        // The whole file is compiled, so a line number is a line of the file.
        let lesson = sources
            .iter()
            .find(|body| body.path.ends_with("01-one-step/topic.mdx"))
            .unwrap();
        assert!(lesson.source.starts_with("+++"));
    }
}
