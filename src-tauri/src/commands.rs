use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use anneal_core::{
    Addresses, Course, CourseBody, CourseSnapshot, FileKind, Outcome, Reply, Severity, Step,
    compile_script, default_log_path, kind_of, link_mdx, mdx_sources, validate,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

/// The course that is open, in memory. Every command works on this course
/// and on no other. The page never names a folder, so course code cannot ask
/// for a file outside the course it belongs to.
pub struct Session {
    pub course: Course,
    /// Built modules by course path: each lesson, prompt, snippet, and
    /// component, compiled and linked. Filled once, when the course is built.
    pub modules: BTreeMap<String, String>,
}

#[derive(Default)]
pub struct Open(pub Mutex<Option<Session>>);

/// The names each module the app provides exports, as the page reported them.
#[derive(Default)]
pub struct AppModules(pub Mutex<BTreeMap<String, Vec<String>>>);

fn with_session<T>(
    open: &State<Open>,
    action: impl FnOnce(&mut Session) -> Result<T, String>,
) -> Result<T, String> {
    let mut guard = open
        .0
        .lock()
        .map_err(|_| "the open course is not available".to_string())?;
    action(guard.as_mut().ok_or("no course is open")?)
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

fn failure(path: &str, message: String) -> CourseDiagnostic {
    eprintln!("error: {message}\n  --> {path}");
    CourseDiagnostic {
        severity: "error",
        message,
        path: Some(path.to_string()),
    }
}

/// How a built module addresses what it imports, for the page. Every address
/// is a path on the `course` scheme, so the page's own module loader follows
/// it.
pub struct Web;

impl Addresses for Web {
    fn course(&self, _importer: &str, path: &str, kind: FileKind) -> String {
        match kind {
            // A script cannot import a picture. It imports a module that
            // says where the picture is.
            FileKind::Media(_) => format!("/{}?module", encode(path)),
            _ => format!("/{}", encode(path)),
        }
    }

    fn app(&self, _importer: &str, module: &str) -> String {
        format!("/@app/{module}")
    }
}

/// A course path as the path of a URL.
pub fn encode(path: &str) -> String {
    let mut out = String::new();
    for byte in path.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(byte as char);
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// Where a course's progress is kept: in the app's own data folder, under a
/// name made from the course's location. A course folder is only source.
fn log_path(app: &AppHandle, root: &Path) -> Result<PathBuf, String> {
    let base = match std::env::var_os("ANNEAL_PROGRESS_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => app
            .path()
            .app_data_dir()
            .map_err(|error| error.to_string())?
            .join("progress"),
    };
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in root.to_string_lossy().bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let path = base.join(format!("{hash:016x}")).join("attempts.jsonl");
    // Progress made before the log moved out of the course folder comes along.
    let old = default_log_path(root);
    if !path.exists() && old.is_file() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        std::fs::copy(&old, &path).map_err(|error| error.to_string())?;
    }
    Ok(path)
}

/// Open one of the courses that ship with this build, and say what the pass
/// over it found. A course with an error is not opened.
#[tauri::command]
pub fn open_example(
    name: String,
    app: AppHandle,
    open: State<Open>,
) -> Result<Vec<CourseDiagnostic>, String> {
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
    let root = std::fs::canonicalize(&found).unwrap_or(found);

    let report = validate(&root);
    let session = if report.ok() {
        let course = Course::open(&root, &log_path(&app, &root)?).map_err(|e| e.to_string())?;
        Some(Session {
            course,
            modules: BTreeMap::new(),
        })
    } else {
        None
    };
    *open
        .0
        .lock()
        .map_err(|_| "the open course is not available".to_string())? = session;
    Ok(report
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
        .collect())
}

#[tauri::command]
pub fn course_snapshot(open: State<Open>) -> Result<CourseSnapshot, String> {
    with_session(&open, |session| {
        session.course.snapshot(now_secs()).map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn current_step(open: State<Open>) -> Result<Option<Step>, String> {
    with_session(&open, |session| {
        session.course.current_step(now_secs()).map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn submit_attempt(reply: Reply, open: State<Open>) -> Result<Outcome, String> {
    with_session(&open, |session| {
        session
            .course
            .submit_attempt(&reply, now_secs())
            .map_err(|e| e.to_string())
    })
}

/// Every MDX file of the open course, for the page to compile.
#[tauri::command]
pub fn course_mdx(open: State<Open>) -> Result<Vec<CourseBody>, String> {
    with_session(&open, |session| {
        mdx_sources(session.course.root()).map_err(|e| e.to_string())
    })
}

#[derive(Deserialize)]
pub struct Compiled {
    path: String,
    code: String,
}

/// Build the open course from the MDX the page compiled. Each compiled file
/// is linked, and every component any of them imports is compiled and linked
/// too, so a course that builds has every module it will ever ask for.
/// Returns what did not build.
#[tauri::command]
pub fn course_build(compiled: Vec<Compiled>, open: State<Open>) -> Result<Vec<CourseDiagnostic>, String> {
    with_session(&open, |session| {
        let root = session.course.root().to_path_buf();
        let mut modules = BTreeMap::new();
        let mut failures = Vec::new();
        let mut wanted = VecDeque::new();
        for file in compiled {
            match link_mdx(&root, &file.path, &file.code, &Web) {
                Ok(module) => {
                    wanted.extend(module.imports.into_iter().map(|path| (path, file.path.clone())));
                    modules.insert(file.path, module.code);
                }
                Err(error) => failures.push(failure(&file.path, error.to_string())),
            }
        }
        let mut failed = Vec::new();
        while let Some((path, importer)) = wanted.pop_front() {
            if modules.contains_key(&path) || failed.contains(&path) {
                continue;
            }
            match kind_of(&path) {
                Some(FileKind::Script) => match compile_script(&root, &path, &Web) {
                    Ok(module) => {
                        wanted.extend(module.imports.into_iter().map(|next| (next, path.clone())));
                        modules.insert(path, module.code);
                    }
                    Err(error) => {
                        failures.push(failure(&path, error.to_string()));
                        failed.push(path);
                    }
                },
                // Every MDX file was compiled by the page. One that is
                // missing here did not compile, and is already reported.
                Some(FileKind::Mdx) => {
                    if !failures.iter().any(|f| f.path.as_deref() == Some(path.as_str())) {
                        failures.push(failure(
                            &importer,
                            format!("it imports `{path}`, which is not part of the course"),
                        ));
                    }
                    failed.push(path);
                }
                _ => {}
            }
        }
        session.modules = modules;
        Ok(failures)
    })
}

/// The names the page's own modules export, so that a course module can
/// import them by name.
#[tauri::command]
pub fn register_app_modules(
    modules: BTreeMap<String, Vec<String>>,
    known: State<AppModules>,
) -> Result<(), String> {
    *known
        .0
        .lock()
        .map_err(|_| "the app modules are not available".to_string())? = modules;
    Ok(())
}

/// True when the app was started to check itself and then exit.
#[tauri::command]
pub fn smoke_enabled() -> bool {
    std::env::var_os("ANNEAL_SMOKE").is_some()
}

/// The end of a self-check: print what the page saw and exit.
#[tauri::command]
pub fn smoke_report(passed: bool, report: String, app: AppHandle) {
    println!("SMOKE {}\n{report}", if passed { "PASS" } else { "FAIL" });
    app.exit(if passed { 0 } else { 1 });
}
