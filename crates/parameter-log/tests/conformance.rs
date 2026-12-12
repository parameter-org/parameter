//! The conformance suite in `conformance/log`: a log folder is read, merged,
//! and joined to its course as the log's specification says: its answers,
//! and its lessons.
//!
//! `PARAMETER_BLESS=1 cargo test -p parameter-log --test conformance` writes
//! each case's `answers`, `lessons`, and `skipped`. Read what it wrote against the
//! specification before committing it.

use std::fs;
use std::path::PathBuf;

use parameter_course::Course;
use parameter_log::Log;
use serde_json::{Value, json};

#[test]
fn a_log_is_read_merged_and_joined_as_the_specification_says() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/log");
    let bless = std::env::var_os("PARAMETER_BLESS").is_some();
    let mut seen = 0;
    let mut names: Vec<_> = fs::read_dir(&folder)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .collect();
    names.sort();
    for dir in names {
        let Ok(text) = fs::read_to_string(dir.join("case.json")) else {
            continue;
        };
        let mut case: Value = serde_json::from_str(&text).unwrap();
        let course = Course::load(&dir.join(case["course"].as_str().unwrap()))
            .0
            .unwrap_or_else(|| panic!("{} does not load", dir.display()));
        let log = Log::open(dir.join(case["log"].as_str().unwrap()))
            .unwrap_or_else(|error| panic!("{}: {error}", dir.display()));
        let source = case["source"].as_str().unwrap();
        let answers = parameter_log::join(&course, log.answers_to(source));
        let got: Vec<Value> = answers.iter().map(|a| serde_json::to_value(a).unwrap()).collect();
        let lessons = parameter_log::join_lessons(&course, log.lessons_of(source));
        let shown: Vec<Value> = lessons.iter().map(|l| serde_json::to_value(l).unwrap()).collect();
        let skipped = log.problems().len();
        if bless {
            case["answers"] = Value::Array(got);
            case["lessons"] = Value::Array(shown);
            case["skipped"] = json!(skipped);
            fs::write(
                dir.join("case.json"),
                serde_json::to_string_pretty(&case).unwrap() + "\n",
            )
            .unwrap();
        } else {
            assert_eq!(
                as_floats(Value::Array(got)),
                as_floats(case["answers"].clone()),
                "{}",
                dir.display()
            );
            assert_eq!(
                as_floats(Value::Array(shown)),
                as_floats(case["lessons"].clone()),
                "{}: lessons",
                dir.display()
            );
            assert_eq!(json!(skipped), case["skipped"], "{}: lines skipped", dir.display());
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
