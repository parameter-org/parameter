//! `parameter new` and `parameter init`: a course from the template.

use std::fs;
use std::path::Path;

use parameter_course::MANIFEST;

use crate::report::Out;
use crate::template::{files, title_from};
use crate::{About, Failure};

/// A course in a new folder.
pub fn new(out: &Out, path: &Path, about: &About) -> Result<bool, Failure> {
    if path.is_file() {
        return Err(Failure(format!("{} is a file", path.display())));
    }
    if path.is_dir() && fs::read_dir(path).is_ok_and(|mut entries| entries.next().is_some()) {
        return Err(Failure(format!(
            "{} already exists and is not empty. `parameter init {}` makes an existing folder a course",
            path.display(),
            path.display()
        )));
    }
    let title = title_of(path, about)?;
    fs::create_dir_all(path).map_err(|error| format!("{}: {error}", path.display()))?;
    for (file, text) in files(&title) {
        write(path, file, &text)?;
    }
    crate::lock::start(path)?;
    out.status("Created", &format!("course \"{title}\" in {}", path.display()));
    out.note(&format!(
        "next: `cd {}`, then `parameter check`. `npm install` there lets it check the components' types too",
        path.display()
    ));
    Ok(true)
}

/// Make an existing folder a course. A file the folder already has is never
/// replaced. The template's topics are added only when there is no source
/// folder yet.
pub fn init(out: &Out, path: &Path, about: &About) -> Result<bool, Failure> {
    if !path.is_dir() {
        return Err(Failure(format!(
            "{} is not a folder. `parameter new {}` creates one",
            path.display(),
            path.display()
        )));
    }
    if path.join(MANIFEST).exists() {
        return Err(Failure(format!(
            "{} already has a {MANIFEST}: it is already a course",
            path.display()
        )));
    }
    let title = title_of(path, about)?;
    let has_source = path.join("src").exists();
    let mut added = Vec::new();
    for (file, text) in files(&title) {
        if path.join(file).exists() || (has_source && file.starts_with("src/")) {
            continue;
        }
        write(path, file, &text)?;
        added.push(file);
    }
    if !path.join(parameter_course::LOCK).exists() {
        crate::lock::start(path)?;
        if path.join(parameter_course::LOCK).exists() {
            added.push(parameter_course::LOCK);
        }
    }
    out.status("Created", &format!("course \"{title}\" in {}", path.display()));
    out.note(&format!("added {}", added.join(", ")));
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

fn write(root: &Path, file: &str, text: &str) -> Result<(), Failure> {
    let path = root.join(file);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    fs::write(&path, text).map_err(|error| Failure(format!("{}: {error}", path.display())))
}
