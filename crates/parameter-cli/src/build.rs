//! `parameter build`: a course as a folder a player can load.
//!
//! The build is written beside its destination and moved into place only when
//! it is complete, so a failed build never leaves half a folder. An existing
//! destination is replaced only when it is empty or is an earlier build.

use std::fs;
use std::path::{Path, PathBuf};

use parameter_compiler::{AppImports, DESCRIPTION, write_dist};
use parameter_course::{Course, Diagnostic, Severity};

use crate::report::{Out, plural, shown};
use crate::toolkit::Toolkit;
use crate::{Failure, Select, select};

/// The folder in a course that a build goes to when `--out` is not given.
pub const DIST: &str = "dist";

pub fn run(out: &Out, path: &Path, select: &Select, dir: Option<&Path>) -> Result<bool, Failure> {
    let courses = select::courses(path, select)?;
    let toolkit = Toolkit::find()?;
    let several = courses.len() > 1;
    let mut ok = true;
    for root in &courses {
        let place = shown(root);
        let (course, diagnostics) = Course::load(root);
        for diagnostic in &diagnostics {
            out.diagnostic(&place, diagnostic);
        }
        let Some(course) = course else {
            out.error(&format!(
                "{} was not built: it has errors. `parameter check` says more",
                place.display()
            ));
            ok = false;
            continue;
        };
        let target = match dir {
            None => root.join(DIST),
            Some(dir) if several => dir.join(course.manifest.short_name()),
            Some(dir) => dir.to_path_buf(),
        };
        if !replaceable(&target) {
            return Err(Failure(format!(
                "{} is not empty and is not a build, so it was left alone. Remove it, or choose another --out",
                shown(&target).display()
            )));
        }
        let compiled = toolkit.compile(&course.mdx_sources()?)?;
        let mut failures: Vec<Diagnostic> = compiled
            .failures
            .into_iter()
            .map(|problem| Diagnostic {
                severity: Severity::Error,
                message: problem.message,
                path: Some(problem.path),
            })
            .collect();
        let staging = staging_folder(&target)?;
        let dist = write_dist(&course, compiled.compiled, &staging, &AppImports::Bare);
        let dist = match dist {
            Ok(dist) => dist,
            Err(error) => {
                let _ = fs::remove_dir_all(&staging);
                return Err(error.into());
            }
        };
        failures.extend(dist.failures);
        if !failures.is_empty() {
            let _ = fs::remove_dir_all(&staging);
            for failure in &failures {
                out.diagnostic(&place, failure);
            }
            out.error(&format!(
                "{} was not built: {}",
                course.manifest.name,
                plural(failures.len(), "file did not build", "files did not build")
            ));
            ok = false;
            continue;
        }
        if target.exists() {
            fs::remove_dir_all(&target).map_err(|error| format!("{}: {error}", target.display()))?;
        }
        fs::rename(&staging, &target).map_err(|error| format!("{}: {error}", target.display()))?;
        out.status(
            "Built",
            &format!(
                "{} to {} ({}, {})",
                course.manifest.name,
                shown(&target).display(),
                plural(dist.modules, "module", "modules"),
                plural(dist.media, "media file", "media files")
            ),
        );
    }
    Ok(ok)
}

/// Whether `target` can be replaced: it is not there, it is empty, or it is
/// an earlier build, with a `course.json`.
fn replaceable(target: &Path) -> bool {
    if !target.exists() {
        return true;
    }
    target.is_dir()
        && (target.join(DESCRIPTION).is_file()
            || fs::read_dir(target).is_ok_and(|mut entries| entries.next().is_none()))
}

/// A folder beside `target`, on the same disk, so the finished build can be
/// moved into place in one step.
fn staging_folder(target: &Path) -> Result<PathBuf, Failure> {
    let parent = target.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    let name = target.file_name().map_or("dist".into(), |name| name.to_string_lossy());
    let staging = parent.join(format!(".{name}.building-{}", std::process::id()));
    let _ = fs::remove_dir_all(&staging);
    Ok(staging)
}
