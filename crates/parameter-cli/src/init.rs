//! `parameter init`: a course from the template, in a new folder or an
//! existing one.

use std::fs;
use std::path::Path;

use parameter_course::{LOCK, MANIFEST};

use crate::report::Out;
use crate::template::{files, title_from};
use crate::{About, Failure};

/// Make `path` a course, creating it when it does not exist. A file already
/// there is never replaced, and the starter topics are added only when there
/// is no `src/` yet, so an empty folder gets the whole template and a folder
/// of notes keeps its notes.
pub fn init(out: &Out, path: &Path, about: &About) -> Result<bool, Failure> {
    if path.is_file() {
        return Err(Failure(format!("{} is a file, not a folder", path.display())));
    }
    if path.join(MANIFEST).exists() {
        return Err(Failure(format!(
            "{} already has a {MANIFEST}: it is already a course",
            path.display()
        )));
    }
    let title = title_of(path, about)?;
    let source = source_of(path, about)?;
    fs::create_dir_all(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let has_source = path.join("src").exists();
    let mut kept = Vec::new();
    for (file, text) in files(&title, &source) {
        if path.join(file).exists() || (has_source && file.starts_with("src/")) {
            kept.push(file);
            continue;
        }
        write(path, file, &text)?;
    }
    if !path.join(LOCK).exists() {
        crate::lock::start(path)?;
    }
    out.status(
        "Created",
        &format!("course \"{title}\" in {}, source {source}", path.display()),
    );
    if !kept.is_empty() {
        out.note(&format!(
            "kept what was already there: {}",
            if has_source {
                "src/ and the files it had".to_string()
            } else {
                kept.join(", ")
            }
        ));
    }
    out.note(&format!(
        "next: `parameter check` in {}. `npm install` there lets it check the components' types too",
        path.display()
    ));
    Ok(true)
}

/// The title from `--title`, or from the folder's name.
fn title_of(path: &Path, about: &About) -> Result<String, Failure> {
    let absolute = std::path::absolute(path).map_err(|error| error.to_string())?;
    let folder = absolute
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    Ok(about
        .title
        .clone()
        .map(|title| title.trim().to_string())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| title_from(&folder)))
}

/// The source from `--source`, or from the Git remote of the repository the
/// folder is in. A course outside Git has to be given one: nothing else says
/// where it will be fetched from.
fn source_of(path: &Path, about: &About) -> Result<String, Failure> {
    if let Some(source) = about.source.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        return Ok(source.to_string());
    }
    // The folder may not exist yet: ask the nearest folder that does, and
    // add the rest of the way.
    let absolute = std::path::absolute(path).map_err(|error| error.to_string())?;
    let existing = absolute.ancestors().find(|dir| dir.is_dir()).unwrap_or(&absolute);
    let rest: Vec<String> = absolute
        .strip_prefix(existing)
        .unwrap_or(Path::new(""))
        .components()
        .map(|part| part.as_os_str().to_string_lossy().to_string())
        .collect();
    match parameter_course::remote_source(existing) {
        Some(remote) if rest.is_empty() => Ok(remote),
        Some(remote) => Ok(format!("{remote}/{}", rest.join("/"))),
        None => Err(Failure(format!(
            "{} is not in a Git repository with a remote, so nothing says where the course will be fetched from. Give it with `--source`, such as `--source github.com/you/{}`",
            path.display(),
            absolute
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| "course".into())
        ))),
    }
}

fn write(root: &Path, file: &str, text: &str) -> Result<(), Failure> {
    let path = root.join(file);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    fs::write(&path, text).map_err(|error| Failure(format!("{}: {error}", path.display())))
}
