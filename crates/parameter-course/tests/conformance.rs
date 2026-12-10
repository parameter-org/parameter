//! The conformance suite in `conformance/`, for the parts this crate
//! implements: loading a course, refusing an invalid one, and grading.

use std::fs;
use std::path::{Path, PathBuf};

use parameter_course::{Answer, Check, Course, Severity};
use serde_json::Value;

fn suite() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance")
}

/// Every case in a folder of the suite: its folder and its `case.json`.
fn cases(folder: &str) -> Vec<(PathBuf, Value)> {
    let mut found: Vec<(PathBuf, Value)> = fs::read_dir(suite().join(folder))
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.join("case.json").is_file())
        .map(|path| {
            let case = serde_json::from_str(&fs::read_to_string(path.join("case.json")).unwrap()).unwrap();
            (path, case)
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    assert!(!found.is_empty(), "no cases in {folder}");
    found
}

fn course_of(dir: &Path, case: &Value) -> PathBuf {
    dir.join(case["course"].as_str().unwrap_or("course"))
}

#[test]
fn a_valid_course_loads_with_no_error() {
    for (dir, case) in cases("course/valid") {
        let (course, diagnostics) = Course::load(&course_of(&dir, &case));
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.severity == Severity::Error).collect();
        assert!(course.is_some() && errors.is_empty(), "{}: {errors:?}", dir.display());
    }
}

#[test]
fn an_invalid_course_is_refused_with_an_error_in_the_file_named() {
    for (dir, case) in cases("course/invalid") {
        let (course, diagnostics) = Course::load(&course_of(&dir, &case));
        assert!(course.is_none(), "{} loaded", dir.display());
        let wanted: Vec<&str> = case["error_in"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let found = diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .any(|d| d.path.as_deref().is_some_and(|path| wanted.contains(&path)));
        assert!(
            found,
            "{}: wanted an error in {wanted:?}, got {diagnostics:?}",
            dir.display()
        );
    }
}

fn check(value: &Value) -> Check {
    let strings = |key: &str| -> Vec<String> {
        value[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().unwrap().to_string())
            .collect()
    };
    match value["kind"].as_str().unwrap() {
        "exact" => Check::Exact {
            accept: strings("accept"),
        },
        "choice" => Check::Choice {
            choices: strings("choices"),
            answer: value["answer"].as_str().unwrap().to_string(),
        },
        "self" => Check::SelfRate {
            criterion: value["criterion"].as_str().unwrap().to_string(),
        },
        "custom" => Check::Custom,
        other => panic!("unknown kind {other}"),
    }
}

#[test]
fn every_check_grades_as_the_specification_says() {
    let cases: Vec<Value> = serde_json::from_str(&fs::read_to_string(suite().join("grading.json")).unwrap()).unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let about = case["about"].as_str().unwrap();
        let given = &case["answer"];
        let answer = Answer {
            text: given["text"].as_str().map(str::to_string),
            choice: given["choice"].as_str().map(str::to_string),
            score: given["score"].as_f64(),
            response: given["response"].as_str().map(str::to_string),
        };
        let pass = case["check"]["pass"].as_f64().unwrap_or(1.0);
        let graded = check(&case["check"]).grade(&answer, pass);
        match &case["result"] {
            Value::String(word) if word == "error" => assert!(graded.is_err(), "{about}: {graded:?}"),
            Value::Null => {
                let graded = graded.unwrap();
                assert_eq!((graded.score, graded.passed), (None, None), "{about}");
            }
            wanted => {
                let graded = graded.unwrap_or_else(|error| panic!("{about}: {error}"));
                let mut got = serde_json::json!({"score": graded.score, "passed": graded.passed});
                if let Some(response) = graded.response {
                    got["response"] = Value::String(response);
                }
                // Scores compare as numbers: 1 and 1.0 are one score.
                assert_eq!(got["score"].as_f64(), wanted["score"].as_f64(), "{about}");
                assert_eq!(got["passed"], wanted["passed"], "{about}");
                assert_eq!(got.get("response"), wanted.get("response"), "{about}");
            }
        }
    }
}
