//! The `parameter` command, run the way an author runs it.
//!
//! The steps that build and render need Node. When there is none, they are
//! skipped, and the test says so.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn parameter(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_parameter"))
        .args(args)
        .arg("--color=never")
        .current_dir(dir)
        .output()
        .unwrap()
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("parameter-cli-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn has_node() -> bool {
    Command::new("node")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success())
}

#[test]
fn a_new_course_passes_every_check_and_builds() {
    let dir = scratch("new");
    let made = parameter(&dir, &["new", "first-course", "--name", "someone/first"]);
    assert!(made.status.success(), "{}", text(&made));
    let course = dir.join("first-course");
    assert!(course.join("parameter.toml").is_file());
    assert!(course.join("src/01-getting-started/topic.mdx").is_file());

    let quick = parameter(&course, &["check", "--quick"]);
    assert!(quick.status.success(), "{}", text(&quick));
    assert!(text(&quick).contains("someone/first"), "{}", text(&quick));

    let listed = parameter(&course, &["list", "--format", "json"]);
    let entries: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    assert_eq!(entries[0]["name"], "someone/first");
    assert_eq!(entries[0]["topics"], 2);

    if !has_node() {
        eprintln!("skipped building and rendering: there is no Node");
        return;
    }
    let checked = parameter(&course, &["check"]);
    assert!(checked.status.success(), "{}", text(&checked));
    assert!(text(&checked).contains("built and rendered"), "{}", text(&checked));
    let built = parameter(&course, &["build"]);
    assert!(built.status.success(), "{}", text(&built));
    let description: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(course.join("dist/course.json")).unwrap()).unwrap();
    assert_eq!(description["name"], "someone/first");
    assert!(course.join("dist/src/components/Pick.tsx.js").is_file());
    // A second build replaces the first.
    let again = parameter(&course, &["build"]);
    assert!(again.status.success(), "{}", text(&again));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_course_with_a_mistake_fails_and_says_where() {
    let dir = scratch("broken");
    assert!(parameter(&dir, &["new", "broken"]).status.success());
    let course = dir.join("broken");
    fs::write(
        course.join("src/01-getting-started/01-a-typed-answer/question.mdx"),
        "+++\n[check]\nkind = \"exact\"\n+++\n\nNo answer.\n",
    )
    .unwrap();
    let checked = parameter(&course, &["check", "--quick", "--format", "json"]);
    assert_eq!(checked.status.code(), Some(1), "{}", text(&checked));
    let reports: serde_json::Value = serde_json::from_slice(&checked.stdout).unwrap();
    assert_eq!(reports[0]["ok"], false);
    assert_eq!(
        reports[0]["diagnostics"][0]["path"],
        "src/01-getting-started/01-a-typed-answer/question.mdx"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_workspace_checks_its_members_and_picks_one_by_name() {
    let dir = scratch("workspace");
    fs::write(dir.join("parameter.toml"), "[workspace]\nmembers = [\"courses/*\"]\n").unwrap();
    assert!(
        parameter(&dir, &["new", "courses/alpha", "--name", "team/alpha"])
            .status
            .success()
    );
    assert!(
        parameter(&dir, &["new", "courses/beta", "--name", "team/beta"])
            .status
            .success()
    );

    let all = parameter(&dir, &["check", "--quick"]);
    assert!(all.status.success(), "{}", text(&all));
    assert!(text(&all).contains("team/alpha") && text(&all).contains("team/beta"));

    let one = parameter(&dir, &["check", "--quick", "--course", "beta"]);
    assert!(one.status.success(), "{}", text(&one));
    assert!(!text(&one).contains("team/alpha"), "{}", text(&one));

    // Inside a member, a command works on that member, or on all with --workspace.
    let inside = parameter(&dir.join("courses/alpha/src"), &["check", "--quick"]);
    assert!(!text(&inside).contains("team/beta"), "{}", text(&inside));
    let everything = parameter(&dir.join("courses/alpha"), &["check", "--quick", "--workspace"]);
    assert!(text(&everything).contains("team/beta"), "{}", text(&everything));

    let missing = parameter(&dir, &["check", "--quick", "--course", "gamma"]);
    assert_eq!(missing.status.code(), Some(2), "{}", text(&missing));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn outside_any_course_the_command_says_how_to_start_one() {
    let dir = scratch("nowhere");
    let checked = parameter(&dir, &["check"]);
    assert_eq!(checked.status.code(), Some(2));
    assert!(text(&checked).contains("parameter new"), "{}", text(&checked));
    let _ = fs::remove_dir_all(&dir);
}
