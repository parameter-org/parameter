//! The conformance suite in `conformance/`, for the parts this crate
//! implements: loading a course, refusing an invalid one, and grading.
//!
//! Run with `PARAMETER_BLESS=1` to write each valid case's `expected.json`
//! instead of comparing with it, after a change to the specification, and
//! read every change before committing it.

use std::fs;
use std::path::{Path, PathBuf};

use parameter_course::{Answer, Check, Course, Severity, read_question};
use serde_json::{Value, json};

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
fn a_valid_course_loads_as_its_case_says() {
    let bless = std::env::var_os("PARAMETER_BLESS").is_some();
    for (dir, case) in cases("course/valid") {
        let (course, diagnostics) = Course::load(&course_of(&dir, &case));
        let errors: Vec<_> = diagnostics.iter().filter(|d| d.severity == Severity::Error).collect();
        assert!(errors.is_empty(), "{}: {errors:?}", dir.display());
        let course = course.unwrap_or_else(|| panic!("{} does not load", dir.display()));
        let found = describe(&course);
        let expected = dir.join("expected.json");
        if bless {
            fs::write(
                &expected,
                format!("{}\n", serde_json::to_string_pretty(&found).unwrap()),
            )
            .unwrap();
        } else {
            let wanted: Value = serde_json::from_str(&fs::read_to_string(&expected).unwrap()).unwrap();
            assert_eq!(found, wanted, "{}", dir.display());
        }
    }
}

/// A loaded course in the shape `conformance/README.md` gives for
/// `expected.json`.
fn describe(course: &Course) -> Value {
    let mut topics: Vec<_> = course.topics.values().collect();
    topics.sort_by_key(|topic| topic.order);
    let topics: Vec<Value> = topics
        .into_iter()
        .map(|topic| {
            let questions: Vec<Value> = course
                .question_order
                .get(&topic.id)
                .into_iter()
                .flatten()
                .filter_map(|name| course.questions.get(name))
                .map(|question| {
                    let mut entry = json!({
                        "name": question.id,
                        "prompt": question.file,
                        "pass": question.pass,
                    });
                    let fields = match &question.check {
                        Check::Choice { options, correct } => {
                            json!({"kind": "choice", "options": options, "correct": correct})
                        }
                        Check::Input { accept } => json!({"kind": "input", "accept": accept}),
                        Check::Custom => json!({"kind": "custom"}),
                    };
                    for (key, value) in fields.as_object().unwrap() {
                        entry[key] = value.clone();
                    }
                    entry
                })
                .collect();
            json!({
                "name": topic.id,
                "title": topic.title,
                "requires": topic.requires,
                "lesson": (!topic.lesson.is_empty()).then(|| topic.lesson_path()),
                "questions": questions,
            })
        })
        .collect();
    let moved: Vec<Value> = course
        .history
        .moved
        .iter()
        .map(|moved| json!({"from": moved.from, "to": moved.to}))
        .collect();
    json!({
        "source": course.manifest.source,
        "parameter": course.manifest.parameter.to_string(),
        "title": course.manifest.title,
        "description": course.manifest.description,
        "topics": topics,
        "moved": moved,
    })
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

#[test]
fn every_check_grades_as_the_specification_says() {
    let cases: Vec<Value> = serde_json::from_str(&fs::read_to_string(suite().join("grading.json")).unwrap()).unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let about = case["about"].as_str().unwrap();
        let read = read_question("a/q", case["question"].as_str().unwrap());
        assert!(read.problems.is_empty(), "{about}: {:?}", read.problems);
        let question = read.file.unwrap();
        let given = &case["answer"];
        let answer = Answer {
            text: given["text"].as_str().map(str::to_string),
            choice: given["choice"].as_u64().map(|n| n as usize),
            score: given["score"].as_f64(),
            response: given["response"].as_str().map(str::to_string),
        };
        let graded = question.check.grade(&answer, question.pass);
        match &case["result"] {
            Value::String(word) if word == "error" => assert!(graded.is_err(), "{about}: {graded:?}"),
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
