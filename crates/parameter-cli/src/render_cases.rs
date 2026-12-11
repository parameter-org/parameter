//! The rendering cases in `conformance/render`: each body, built by the
//! builder and rendered by the toolkit, exactly as `parameter check` does, is
//! the HTML its case says, or is refused at the step its case says.
//!
//! `PARAMETER_BLESS=1 cargo test -p parameter-cli render_cases` writes each
//! case's expected HTML. Read what it wrote against the specification before
//! committing it.

use std::fs;
use std::path::{Path, PathBuf};

use parameter_compiler::build_course;
use parameter_course::Course;
use serde_json::Value;

use crate::check::{Scratch, scratch_folder, write_scratch};
use crate::toolkit::Toolkit;

/// Where the case's body goes in the scratch course: a snippet, so its header
/// is its own and not a topic's.
const BODY: &str = "src/case.mdx";

/// HTML as the cases compare it. A renderer may add hints of its own, such as
/// React's preload for an image, and may break lines between elements:
/// neither is the body's.
fn comparable(html: &str) -> String {
    let mut text = html.to_string();
    while let Some(start) = text.find("<link rel=\"preload\"") {
        let end = text[start..].find("/>").map_or(text.len(), |at| start + at + 2);
        text.replace_range(start..end, "");
    }
    let mut out = String::new();
    let mut pending = String::new();
    for c in text.chars() {
        if c.is_whitespace() && out.ends_with('>') {
            pending.push(c);
            continue;
        }
        if !pending.is_empty() {
            // Whitespace between two tags that breaks a line is not text.
            if !(c == '<' && pending.contains('\n')) {
                out.push_str(&pending);
            }
            pending.clear();
        }
        out.push(c);
    }
    out.trim().to_string()
}

/// A scratch course whose one snippet is the case's body.
fn course_with(body: &str, at: &Path) -> Course {
    let _ = fs::remove_dir_all(at);
    fs::create_dir_all(at.join("src/a/q")).unwrap();
    fs::write(
        at.join("parameter.toml"),
        "[course]\ntitle = \"Case\"\nparameter = \"0.1\"\n",
    )
    .unwrap();
    fs::write(at.join("src/a/topic.mdx"), "A lesson.\n").unwrap();
    fs::write(
        at.join("src/a/q/question.mdx"),
        "+++\nkind = \"exact\"\naccept = [\"5\"]\n+++\n\nWhat is 2 + 3?\n",
    )
    .unwrap();
    fs::write(at.join(BODY), body).unwrap();
    let (course, diagnostics) = Course::load(at);
    course.unwrap_or_else(|| panic!("the scratch course does not load: {diagnostics:?}"))
}

#[test]
fn each_body_renders_as_the_specification_says() {
    let Ok(toolkit) = Toolkit::find() else {
        eprintln!("skipped the rendering cases: there is no Node");
        return;
    };
    let cases = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/render");
    let bless = std::env::var_os("PARAMETER_BLESS").is_some();
    let mut names: Vec<String> = fs::read_dir(&cases)
        .unwrap()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    assert!(!names.is_empty());
    for name in names {
        let dir = cases.join(&name);
        let case: Value = serde_json::from_str(&fs::read_to_string(dir.join("case.json")).unwrap()).unwrap();
        let body = fs::read_to_string(dir.join(case["body"].as_str().unwrap())).unwrap();
        let at = scratch_folder().unwrap();
        let course = course_with(&body, &at);
        let built = build_course(&course, &Scratch);
        if case["error"] == "compile" {
            assert!(
                built
                    .failures
                    .iter()
                    .any(|failure| failure.path.as_deref() == Some(BODY)),
                "{name}: the body compiled"
            );
            let _ = fs::remove_dir_all(&at);
            continue;
        }
        assert!(built.failures.is_empty(), "{name}: {:?}", built.failures);
        write_scratch(&at, &built).unwrap();
        let rendered = toolkit.render(&at, &[BODY.to_string()]).unwrap();
        let _ = fs::remove_dir_all(&at);
        if case["error"] == "render" {
            assert!(!rendered.failures.is_empty(), "{name}: the body rendered");
            continue;
        }
        assert!(
            rendered.failures.is_empty(),
            "{name}: {:?}",
            rendered.failures.iter().map(|f| &f.message).collect::<Vec<_>>()
        );
        let html = &rendered.html[BODY];
        let expected = dir.join(case["html"].as_str().unwrap());
        if bless {
            fs::write(&expected, format!("{}\n", comparable(html))).unwrap();
            continue;
        }
        assert_eq!(
            comparable(html),
            comparable(&fs::read_to_string(&expected).unwrap()),
            "{name}"
        );
    }
}
