//! The `parameter` command, run the way an author runs it.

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

#[test]
fn a_new_course_passes_every_check_and_builds() {
    let dir = scratch("init");
    // Outside Git, nothing says where the course will be fetched from.
    let unnamed = parameter(&dir, &["init", "first-course"]);
    assert_eq!(unnamed.status.code(), Some(2), "{}", text(&unnamed));
    assert!(text(&unnamed).contains("--source"), "{}", text(&unnamed));
    assert!(!dir.join("first-course").exists());

    // In a repository, the course is named by its remote and its folder.
    for args in [
        &["init", "-q"][..],
        &["remote", "add", "origin", "git@github.com:someone/music.git"],
    ] {
        let git = Command::new("git").args(args).current_dir(&dir).output().unwrap();
        assert!(git.status.success(), "{}", text(&git));
    }
    let made = parameter(&dir, &["init", "first-course", "--title", "First steps"]);
    assert!(made.status.success(), "{}", text(&made));
    let course = dir.join("first-course");
    assert!(course.join("parameter.toml").is_file());
    assert!(course.join("parameter.lock").is_file());
    assert!(course.join("src/01-getting-started/topic.mdx").is_file());

    // A new course's lock file is current from the start.
    let checked = parameter(&course, &["check"]);
    assert!(checked.status.success(), "{}", text(&checked));
    assert!(text(&checked).contains("First steps"), "{}", text(&checked));
    assert!(
        text(&checked).contains("5 lessons and questions built"),
        "{}",
        text(&checked)
    );

    let listed = parameter(&course, &["list", "--format", "json"]);
    let entries: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    assert_eq!(entries[0]["source"], "github.com/someone/music/first-course");
    assert_eq!(entries[0]["topics"], 2);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_course_with_a_mistake_fails_and_says_where() {
    let dir = scratch("broken");
    assert!(
        parameter(&dir, &["init", "broken", "--source", "example.com/broken"])
            .status
            .success()
    );
    let course = dir.join("broken");
    fs::write(
        course.join("src/01-getting-started/01-a-typed-answer/question.mdx"),
        "import { Input } from \"parameter\"\n\nNo answer.\n\n<Input />\n",
    )
    .unwrap();
    let checked = parameter(&course, &["check", "--format", "json"]);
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
fn a_folder_of_courses_checks_each_and_picks_one_by_its_folder() {
    let dir = scratch("folder");
    assert!(
        parameter(
            &dir,
            &[
                "init",
                "courses/alpha",
                "--title",
                "Alpha course",
                "--source",
                "example.com/alpha"
            ]
        )
        .status
        .success()
    );
    assert!(
        parameter(
            &dir,
            &[
                "init",
                "courses/beta",
                "--title",
                "Beta course",
                "--source",
                "example.com/beta"
            ]
        )
        .status
        .success()
    );

    let all = parameter(&dir, &["check"]);
    assert!(all.status.success(), "{}", text(&all));
    assert!(text(&all).contains("Alpha course") && text(&all).contains("Beta course"));

    let by_source = parameter(&dir, &["check", "--course", "example.com/alpha"]);
    assert!(by_source.status.success(), "{}", text(&by_source));
    assert!(!text(&by_source).contains("Beta course"), "{}", text(&by_source));

    let one = parameter(&dir, &["check", "--course", "beta"]);
    assert!(one.status.success(), "{}", text(&one));
    assert!(!text(&one).contains("Alpha course"), "{}", text(&one));

    // Inside a course, a command works on that course.
    let inside = parameter(&dir.join("courses/alpha/src"), &["check"]);
    assert!(!text(&inside).contains("Beta course"), "{}", text(&inside));

    let missing = parameter(&dir, &["check", "--course", "gamma"]);
    assert_eq!(missing.status.code(), Some(2), "{}", text(&missing));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_moved_topic_is_recorded_and_what_requires_it_follows() {
    let dir = scratch("lock");
    assert!(
        parameter(&dir, &["init", "music", "--source", "example.com/music"])
            .status
            .success()
    );
    let course = dir.join("music");
    fs::create_dir_all(course.join("src/01-basics")).unwrap();
    fs::rename(
        course.join("src/01-getting-started"),
        course.join("src/01-basics/start"),
    )
    .unwrap();

    // The course has changed since the lock file was written.
    let stale = parameter(&course, &["check"]);
    assert_eq!(stale.status.code(), Some(1), "{}", text(&stale));
    assert!(text(&stale).contains("parameter lock"), "{}", text(&stale));

    // Its questions moved with it, so the move is recorded without asking,
    // and the topic that required it is pointed at its new name.
    let locked = parameter(&course, &["lock"]);
    assert!(locked.status.success(), "{}", text(&locked));
    assert!(
        text(&locked).contains("renamed `getting-started` to `basics/start`"),
        "{}",
        text(&locked)
    );
    let history = fs::read_to_string(course.join("parameter.lock")).unwrap();
    assert!(
        history.contains("from = \"getting-started\"\nto = [\"basics/start\"]"),
        "{history}"
    );
    let checked = parameter(&course, &["check"]);
    assert!(checked.status.success(), "{}", text(&checked));

    // A topic removed, with no one to ask, needs to be said.
    fs::remove_dir_all(course.join("src/02-components")).unwrap();
    let unsaid = parameter(&course, &["lock"]);
    assert_eq!(unsaid.status.code(), Some(2), "{}", text(&unsaid));
    assert!(text(&unsaid).contains("--removed components"), "{}", text(&unsaid));
    let said = parameter(&course, &["lock", "--removed", "components"]);
    assert!(said.status.success(), "{}", text(&said));
    assert!(parameter(&course, &["check"]).status.success());

    // Without a lock file, nothing records the history, and check says so.
    fs::remove_file(course.join("parameter.lock")).unwrap();
    let missing = parameter(&course, &["check"]);
    assert_eq!(missing.status.code(), Some(1), "{}", text(&missing));
    assert!(text(&missing).contains("parameter lock"), "{}", text(&missing));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn init_fills_an_existing_folder_and_replaces_nothing() {
    let dir = scratch("existing");
    let notes = dir.join("notes");
    fs::create_dir_all(notes.join("src/01-mine/q")).unwrap();
    fs::write(notes.join("README.md"), "My notes.\n").unwrap();
    fs::write(notes.join("src/01-mine/topic.mdx"), "Mine.\n").unwrap();
    fs::write(
        notes.join("src/01-mine/q/question.mdx"),
        "import { Input } from \"parameter\"\n\nWhat is 2 + 3?\n\n<Input answer=\"5\" />\n",
    )
    .unwrap();
    let made = parameter(&dir, &["init", "notes", "--source", "example.com/notes"]);
    assert!(made.status.success(), "{}", text(&made));
    // What was there stays, and the starter topics are not added beside it.
    assert_eq!(fs::read_to_string(notes.join("README.md")).unwrap(), "My notes.\n");
    assert!(!notes.join("src/01-getting-started").exists());
    assert!(notes.join("parameter.toml").is_file() && notes.join("parameter.lock").is_file());
    let checked = parameter(&notes, &["check"]);
    assert!(checked.status.success(), "{}", text(&checked));
    // A second init leaves a course alone.
    assert_eq!(
        parameter(&dir, &["init", "notes", "--source", "example.com/notes"])
            .status
            .code(),
        Some(2)
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn outside_any_course_the_command_says_how_to_start_one() {
    let dir = scratch("nowhere");
    let checked = parameter(&dir, &["check"]);
    assert_eq!(checked.status.code(), Some(2));
    assert!(text(&checked).contains("parameter init"), "{}", text(&checked));
    let _ = fs::remove_dir_all(&dir);
}
