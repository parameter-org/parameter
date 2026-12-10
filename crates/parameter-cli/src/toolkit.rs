//! The JavaScript half of the command, run with Node.
//!
//! Compiling MDX needs the MDX compiler, which is JavaScript, and rendering a
//! built lesson needs React. Both are bundled, with the same MDX setup the app
//! uses, into one file this binary carries. It is written to a cache folder
//! the first time it is needed and run with the `node` on the `PATH`, or the
//! one `PARAMETER_NODE` names.

use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use parameter_compiler::CompiledMdx;
use parameter_course::CourseBody;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::Failure;

/// `packages/course/toolkit.ts`, bundled by `npm run build:cli-assets`.
const SCRIPT: &str = include_str!("../assets/toolkit.mjs");
/// The oldest Node the toolkit runs on.
const OLDEST_NODE: u32 = 20;

pub struct Toolkit {
    node: PathBuf,
    script: PathBuf,
}

/// Something the toolkit could not compile or render.
#[derive(Deserialize)]
pub struct Problem {
    pub path: String,
    pub message: String,
}

#[derive(Deserialize)]
pub struct Compiled {
    pub compiled: Vec<CompiledMdx>,
    pub failures: Vec<Problem>,
}

#[derive(Deserialize)]
struct Rendered {
    failures: Vec<Problem>,
}

impl Toolkit {
    /// Find Node and write the toolkit where it can be run.
    pub fn find() -> Result<Self, Failure> {
        let node = env::var_os("PARAMETER_NODE").map_or_else(|| PathBuf::from("node"), PathBuf::from);
        let version = Command::new(&node).arg("--version").output().map_err(|_| {
            Failure(format!(
                "Node was not found. Building lessons and questions needs Node {OLDEST_NODE} or later, from https://nodejs.org. `parameter check --quick` checks the folder and the headers without it"
            ))
        })?;
        let text = String::from_utf8_lossy(&version.stdout);
        let major = text
            .trim()
            .trim_start_matches('v')
            .split('.')
            .next()
            .and_then(|major| major.parse::<u32>().ok());
        match major {
            Some(major) if major >= OLDEST_NODE => {}
            _ => {
                return Err(Failure(format!(
                    "Node {} is too old. Building lessons and questions needs Node {OLDEST_NODE} or later",
                    text.trim()
                )));
            }
        }
        let script = cached_script()?;
        Ok(Self { node, script })
    }

    pub fn compile(&self, sources: &[CourseBody]) -> Result<Compiled, Failure> {
        self.run(&["compile"], sources)
    }

    pub fn render(&self, out: &Path, bodies: &[String]) -> Result<Vec<Problem>, Failure> {
        let out = out.to_string_lossy();
        let rendered: Rendered = self.run(&["render", &out], bodies)?;
        Ok(rendered.failures)
    }

    fn run<T: DeserializeOwned, I: serde::Serialize + ?Sized>(&self, args: &[&str], input: &I) -> Result<T, Failure> {
        let mut child = Command::new(&self.node)
            .arg(&self.script)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| Failure(format!("Node could not be started: {error}")))?;
        let body = serde_json::to_vec(input).map_err(|error| error.to_string())?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(&body).map_err(|error| error.to_string())?;
        }
        let output = child.wait_with_output().map_err(|error| error.to_string())?;
        if !output.status.success() {
            return Err(Failure(format!(
                "the toolkit stopped while running `{}`: {}",
                args[0],
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        serde_json::from_slice(&output.stdout)
            .map_err(|error| Failure(format!("the toolkit's answer could not be read: {error}")))
    }
}

/// The toolkit, written once to a folder named for this version and its
/// contents, so two versions of the command never share one.
fn cached_script() -> Result<PathBuf, Failure> {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in SCRIPT.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let dir = env::temp_dir().join(format!("parameter-{}-{hash:016x}", env!("CARGO_PKG_VERSION")));
    let script = dir.join("toolkit.mjs");
    if !script.is_file() {
        fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
        // Written beside, then moved, so a run that is stopped halfway leaves nothing behind.
        let partial = dir.join(format!("toolkit.{}.tmp", std::process::id()));
        fs::write(&partial, SCRIPT).map_err(|error| format!("{}: {error}", partial.display()))?;
        fs::rename(&partial, &script).map_err(|error| format!("{}: {error}", script.display()))?;
    }
    Ok(script)
}
