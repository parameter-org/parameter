//! The compile cases in `conformance/compile`: each body compiles in the
//! dialect the course format pins, or is refused, as its case says.

use std::fs;
use std::path::PathBuf;

use parameter_compiler::{Body, compile_mdx};
use serde_json::Value;

#[test]
fn each_body_compiles_or_is_refused_as_its_case_says() {
    let cases = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/compile");
    let mut names: Vec<_> = fs::read_dir(&cases)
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
        let compiled = compile_mdx(&body, Body::of(case["body"].as_str().unwrap()));
        if case["compiles"].as_bool().unwrap() {
            assert!(compiled.is_ok(), "{name}: {}", compiled.unwrap_err());
        } else {
            assert!(compiled.is_err(), "{name}: it compiled");
        }
    }
}

/// The build cases in `conformance/build`: each course builds, every file it
/// imports included, or fails in a file its case names.
#[test]
fn each_course_builds_or_fails_where_its_case_says() {
    struct AsWritten;
    impl parameter_compiler::Addresses for AsWritten {
        fn course(&self, _importer: &str, path: &str, _kind: parameter_course::FileKind) -> String {
            path.to_string()
        }
        fn app(&self, _importer: &str, module: &str) -> String {
            module.to_string()
        }
    }
    let cases = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/build");
    let mut names: Vec<_> = fs::read_dir(&cases)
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
        let wanted: Vec<&str> = case["error_in"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p.as_str().unwrap())
            .collect();
        let (course, mut found) = parameter_course::Course::load(&dir.join(case["course"].as_str().unwrap()));
        if let Some(course) = course {
            found.extend(parameter_compiler::build_course(&course, &AsWritten).failures);
        }
        let errors: Vec<_> = found
            .iter()
            .filter(|d| d.severity == parameter_course::Severity::Error)
            .collect();
        if wanted.is_empty() {
            assert!(errors.is_empty(), "{name}: {errors:?}");
        } else {
            assert!(
                errors
                    .iter()
                    .any(|d| d.path.as_deref().is_some_and(|path| wanted.contains(&path))),
                "{name}: wanted an error in {wanted:?}, found {errors:?}"
            );
        }
    }
}
