//! The attempt log: one JSON object per line, one line per rated answer. It
//! is the learner's only record, and it is not part of the course.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use parameter_course::Error;

use crate::err;
use crate::scheduler::Attempt;

/// Every attempt in the log, in file order. A missing file is an empty log,
/// and a last line with no newline is a write that did not finish.
pub(crate) fn read_log(path: &Path) -> Result<Vec<Attempt>, Error> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(path).map_err(|error| err(error.to_string()))?;
    let complete = text.ends_with('\n') || text.is_empty();
    let mut lines = text.lines().collect::<Vec<_>>();
    if !complete {
        lines.pop();
    }
    let mut attempts = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let attempt = serde_json::from_str::<Attempt>(line)
            .map_err(|error| err(format!("attempt log line {} is not an attempt: {error}", index + 1)))?;
        attempts.push(attempt);
    }
    Ok(attempts)
}

pub(crate) fn append_log(path: &Path, attempt: &Attempt) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| err(error.to_string()))?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| err(error.to_string()))?;
    let encoded = serde_json::to_string(attempt).map_err(|error| err(error.to_string()))?;
    writeln!(file, "{encoded}").map_err(|error| err(error.to_string()))?;
    file.sync_all().map_err(|error| err(error.to_string()))?;
    Ok(())
}
