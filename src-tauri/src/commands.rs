use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use anneal_core::{
    CourseBody, CourseFileBody, CourseSnapshot, Outcome, Reply, Severity, Step, bodies,
    course_file as read_file, current_step as load_step, fingerprint, snapshot,
    submit_attempt as commit_attempt, validate,
};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

/// The course that is open. Every command below works on this folder and on
/// no other. The page never names a folder to read, so course code cannot ask
/// for a file outside the course it belongs to.
#[derive(Default)]
pub struct Open(Mutex<Option<PathBuf>>);

fn root(open: &State<Open>) -> Result<PathBuf, String> {
    open.0
        .lock()
        .map_err(|_| "the open course is not available".to_string())?
        .clone()
        .ok_or_else(|| "no course is open".to_string())
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

#[derive(Serialize)]
pub struct CourseDiagnostic {
    pub severity: &'static str,
    pub message: String,
    pub path: Option<String>,
}

/// Open one of the courses that ship with this build, and say what the pass
/// over it found. The app calls this once, before the first question.
#[tauri::command]
pub fn open_example(name: String, open: State<Open>) -> Result<Vec<CourseDiagnostic>, String> {
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("Unknown example course.".into());
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let found = [
        manifest.join("../examples").join(&name),
        manifest.join("../../examples").join(&name),
    ]
    .into_iter()
    .find(|candidate| candidate.join("topics").is_dir())
    .ok_or_else(|| format!("The {name} example is not in this build."))?;
    let found = std::fs::canonicalize(&found).unwrap_or(found);
    let diagnostics = diagnose(&found);
    *open
        .0
        .lock()
        .map_err(|_| "the open course is not available".to_string())? = Some(found);
    Ok(diagnostics)
}

/// The same pass as the `anneal-validate` command.
fn diagnose(root: &Path) -> Vec<CourseDiagnostic> {
    validate(root)
        .diagnostics
        .into_iter()
        .map(|diagnostic| {
            let severity = match diagnostic.severity {
                Severity::Error => "error",
                Severity::Warning => "warning",
            };
            match &diagnostic.path {
                Some(path) => eprintln!("{severity}: {}\n  --> {path}", diagnostic.message),
                None => eprintln!("{severity}: {}", diagnostic.message),
            }
            CourseDiagnostic {
                severity,
                message: diagnostic.message,
                path: diagnostic.path,
            }
        })
        .collect()
}

#[tauri::command]
pub fn course_snapshot(open: State<Open>) -> Result<CourseSnapshot, String> {
    snapshot(&root(&open)?, now_secs()).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn current_step(open: State<Open>) -> Result<Option<Step>, String> {
    load_step(&root(&open)?, now_secs()).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn submit_attempt(reply: Reply, open: State<Open>) -> Result<Outcome, String> {
    commit_attempt(&root(&open)?, &reply, now_secs()).map_err(|error| error.to_string())
}

/// One file of the open course, for the build. The path is relative to the
/// course and cannot leave it or enter a hidden directory.
#[tauri::command]
pub fn course_file(path: String, open: State<Open>) -> Result<CourseFileBody, String> {
    read_file(&root(&open)?, &path).map_err(|error| error.to_string())
}

/// Every lesson and prompt of the open course, for the build.
#[tauri::command]
pub fn course_bodies(open: State<Open>) -> Result<Vec<CourseBody>, String> {
    bodies(&root(&open)?).map_err(|error| error.to_string())
}

/// A value that changes when any file of the open course changes.
#[tauri::command]
pub fn course_fingerprint(open: State<Open>) -> Result<String, String> {
    fingerprint(&root(&open)?).map_err(|error| error.to_string())
}

/// Where a built course is kept: one file per build key, in the app's cache.
fn build_file(app: &AppHandle, key: &str) -> Result<PathBuf, String> {
    if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("that is not a build key".into());
    }
    let dir = app
        .path()
        .app_cache_dir()
        .map_err(|error| error.to_string())?
        .join("builds");
    Ok(dir.join(format!("{key}.json")))
}

/// A course that was built before, or nothing.
#[tauri::command]
pub fn build_read(key: String, app: AppHandle) -> Result<Option<String>, String> {
    let file = build_file(&app, &key)?;
    Ok(std::fs::read_to_string(file).ok())
}

/// Keep a built course. Older builds are removed, so the cache holds one.
#[tauri::command]
pub fn build_write(key: String, built: String, app: AppHandle) -> Result<(), String> {
    let file = build_file(&app, &key)?;
    let Some(dir) = file.parent() else {
        return Ok(());
    };
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    std::fs::write(file, built).map_err(|error| error.to_string())
}
