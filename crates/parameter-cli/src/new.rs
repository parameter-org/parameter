//! `parameter new` and `parameter init`: a course from the template.

use std::fs;
use std::path::Path;

use parameter_course::{MANIFEST, Workspace, valid_name};

use crate::report::{Out, shown};
use crate::template::{files, name_from, title_from};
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
    let (name, title) = names(path, about)?;
    fs::create_dir_all(path).map_err(|error| format!("{}: {error}", path.display()))?;
    for (file, text) in files(&name, &title) {
        write(path, file, &text)?;
    }
    out.status("Created", &format!("course `{name}` in {}", path.display()));
    after(out, path);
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
            "{} already has a {MANIFEST}: it is already a course or a workspace",
            path.display()
        )));
    }
    let (name, title) = names(path, about)?;
    let has_source = path.join("src").exists();
    let mut added = Vec::new();
    for (file, text) in files(&name, &title) {
        if path.join(file).exists() || (has_source && file.starts_with("src/")) {
            continue;
        }
        write(path, file, &text)?;
        added.push(file);
    }
    out.status("Created", &format!("course `{name}` in {}", path.display()));
    out.note(&format!("added {}", added.join(", ")));
    after(out, path);
    Ok(true)
}

/// The name and title from the flags, or from the folder's name.
fn names(path: &Path, about: &About) -> Result<(String, String), Failure> {
    let absolute = std::path::absolute(path).map_err(|error| error.to_string())?;
    let folder = absolute
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    let name = about.name.clone().unwrap_or_else(|| name_from(&folder));
    if !valid_name(&name) {
        return Err(Failure(format!(
            "`{name}` is not a usable course name. A name is lowercase letters, digits, and `-`, with an optional owner and a `/`. Give one with --name, as in `--name someone/intervals`"
        )));
    }
    let title = about
        .title
        .clone()
        .map(|title| title.trim().to_string())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| title_from(&folder));
    Ok((name, title))
}

fn write(root: &Path, file: &str, text: &str) -> Result<(), Failure> {
    let path = root.join(file);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    fs::write(&path, text).map_err(|error| Failure(format!("{}: {error}", path.display())))
}

/// Say whether the new course is in a workspace.
fn after(out: &Out, path: &Path) {
    let Ok(course) = fs::canonicalize(path) else {
        return;
    };
    for dir in course.ancestors().skip(1) {
        if !dir.join(MANIFEST).is_file() {
            continue;
        }
        let Ok(workspace) = Workspace::load(dir) else {
            continue;
        };
        if workspace.members.contains(&course) {
            out.note(&format!("it is a member of the workspace at {}", shown(dir).display()));
        } else {
            out.note(&format!(
                "the workspace at {} does not list it. Add its folder to `members` in {}",
                shown(dir).display(),
                shown(&dir.join(MANIFEST)).display()
            ));
        }
        return;
    }
}
