//! The compile cases in `conformance/compile`: each body compiles in the
//! dialect the course format pins, or is refused, as its case says.

use std::fs;
use std::path::PathBuf;

use parameter_compiler::compile_mdx;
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
        let compiled = compile_mdx(&body);
        if case["compiles"].as_bool().unwrap() {
            assert!(compiled.is_ok(), "{name}: {}", compiled.unwrap_err());
        } else {
            assert!(compiled.is_err(), "{name}: it compiled");
        }
    }
}
