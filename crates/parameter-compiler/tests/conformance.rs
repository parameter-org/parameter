//! The conformance suite in `conformance/`: a valid course is described, in
//! `course.json`, exactly as its case says. Run with `PARAMETER_BLESS=1` to
//! write the descriptions instead, after a change to the specification, and
//! read every change before committing it.

use std::fs;
use std::path::PathBuf;

use parameter_compiler::description;
use parameter_course::Course;
use serde_json::Value;

#[test]
fn a_valid_course_is_described_as_its_case_says() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/course/valid");
    let bless = std::env::var_os("PARAMETER_BLESS").is_some();
    let mut seen = 0;
    for entry in fs::read_dir(&folder).unwrap().flatten() {
        let dir = entry.path();
        let Ok(text) = fs::read_to_string(dir.join("case.json")) else {
            continue;
        };
        let case: Value = serde_json::from_str(&text).unwrap();
        let root = dir.join(case["course"].as_str().unwrap_or("course"));
        let course = Course::load(&root)
            .0
            .unwrap_or_else(|| panic!("{} does not load", dir.display()));
        let found = description(&course);
        let expected = dir.join("course.json");
        if bless {
            fs::write(&expected, &found).unwrap();
        } else {
            let wanted: Value = serde_json::from_str(&fs::read_to_string(&expected).unwrap()).unwrap();
            let got: Value = serde_json::from_str(&found).unwrap();
            assert_eq!(got, wanted, "{}", dir.display());
        }
        seen += 1;
    }
    assert!(seen > 0);
}
