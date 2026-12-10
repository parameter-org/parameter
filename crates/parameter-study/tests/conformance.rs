//! The conformance suite in `conformance/log`: a log is read and joined to
//! its course as Attempt log 2 says.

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
            let got: Vec<Value> = attempts.iter().map(|a| serde_json::to_value(a).unwrap()).collect();
            assert_eq!(
                as_floats(Value::Array(got)),
                as_floats(case["attempts"].clone()),
                "{}",
                dir.display()
            );
        }
        seen += 1;
    }
    assert!(seen > 0);
}

/// Every number as a float, since `1` and `1.0` are one score.
fn as_floats(value: Value) -> Value {
    match value {
        Value::Number(n) => n
            .as_f64()
            .and_then(serde_json::Number::from_f64)
            .map_or(Value::Null, Value::Number),
        Value::Array(items) => Value::Array(items.into_iter().map(as_floats).collect()),
        Value::Object(map) => Value::Object(map.into_iter().map(|(k, v)| (k, as_floats(v))).collect()),
        other => other,
    }
}
