//! The conformance suite in `conformance/log`: a log is read and joined to
//! its course as Attempt log 1 says.

use std::fs;
use std::path::PathBuf;

use parameter_course::Course;
use parameter_study::Session;
use serde_json::{Value, json};

#[test]
fn a_log_is_read_and_joined_as_the_specification_says() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/log");
    let mut seen = 0;
    for entry in fs::read_dir(&folder).unwrap().flatten() {
        let dir = entry.path();
        let Ok(text) = fs::read_to_string(dir.join("case.json")) else {
            continue;
        };
        let case: Value = serde_json::from_str(&text).unwrap();
        let course = Course::load(&dir.join(case["course"].as_str().unwrap()))
            .0
            .unwrap_or_else(|| panic!("{} does not load", dir.display()));
        let opened = Session::open(course, &dir.join(case["log"].as_str().unwrap()), 0.9);
        if case["error"] == json!(true) {
            assert!(opened.is_err(), "{}: the log was read", dir.display());
        } else {
            let session = opened.unwrap_or_else(|error| panic!("{}: {error}", dir.display()));
            // In the order the specification gives: by time, then by place in the file.
            let mut attempts = session.attempts().to_vec();
            attempts.sort_by_key(|attempt| attempt.at);
            let got: Vec<Value> = attempts
                .iter()
                .map(|a| json!({"at": a.at, "question": a.question, "rating": u8::from(a.rating)}))
                .collect();
            assert_eq!(Value::Array(got), case["attempts"], "{}", dir.display());
        }
        seen += 1;
    }
    assert!(seen > 0);
}
