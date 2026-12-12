//! Where a course comes from, which is what identifies it.
//!
//! A course in a Git checkout with a remote is identified by the repository
//! and its folder in it: `github.com/someone/intervals`, or
//! `github.com/parameter-org/parameter/examples/intervals`. A version is a
//! tag, not part of the source. Any other course is identified by its folder.
//!
//! Nothing in the course's own files says where it comes from, so a fork is
//! simply a new source and needs no edit. The remote is read from the
//! checkout's `.git/config`, so no Git program is needed.

use std::fs;
use std::path::{Path, PathBuf};

/// Where the course in `root` comes from.
pub fn source(root: &Path) -> String {
    let root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    if let Some((checkout, remote)) = checkout(&root) {
        let inside = root
            .strip_prefix(&checkout)
            .map(|path| {
                path.components()
                    .map(|part| part.as_os_str().to_string_lossy().to_string())
                    .collect::<Vec<_>>()
                    .join("/")
            })
            .unwrap_or_default();
        if inside.is_empty() {
            return remote;
        }
        return format!("{remote}/{inside}");
    }
    root.to_string_lossy().to_string()
}

/// The checkout `root` is in, and its remote as a source: the nearest folder
/// at or above it with a `.git`, and its `origin`, or else its first remote.
fn checkout(root: &Path) -> Option<(PathBuf, String)> {
    let mut dir = Some(root);
    while let Some(here) = dir {
        let dot = here.join(".git");
        if dot.exists() {
            let config = git_dir(&dot).map(|git| config_path(&git))?;
            let text = fs::read_to_string(config).ok()?;
            return remote(&text).map(|url| (here.to_path_buf(), url));
        }
        dir = here.parent();
    }
    None
}

/// The Git directory a `.git` entry stands for: the folder itself, or the
/// one a `.git` file names, as a worktree or a submodule has.
fn git_dir(dot: &Path) -> Option<PathBuf> {
    if dot.is_dir() {
        return Some(dot.to_path_buf());
    }
    let text = fs::read_to_string(dot).ok()?;
    let named = text.trim().strip_prefix("gitdir:")?.trim();
    let path = Path::new(named);
    Some(if path.is_absolute() {
        path.to_path_buf()
    } else {
        dot.parent()?.join(path)
    })
}

/// A worktree keeps its remotes in the main repository's config.
fn config_path(git: &Path) -> PathBuf {
    common_dir(git).join("config")
}

/// The main repository's Git directory: a worktree's names it in
/// `commondir`, and holds its branches there.
fn common_dir(git: &Path) -> PathBuf {
    if let Ok(common) = fs::read_to_string(git.join("commondir")) {
        let common = Path::new(common.trim());
        return if common.is_absolute() {
            common.to_path_buf()
        } else {
            git.join(common)
        };
    }
    git.to_path_buf()
}

/// The commit the course in `root` is at, when it is in a Git checkout: the
/// version a player records in the log. `None` outside a checkout, or for a
/// branch with no commit yet. Read from the checkout's files, so no Git
/// program is needed.
pub fn revision(root: &Path) -> Option<String> {
    let root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let dot = root.ancestors().map(|dir| dir.join(".git")).find(|dot| dot.exists())?;
    let git = git_dir(&dot)?;
    let head = fs::read_to_string(git.join("HEAD")).ok()?;
    let head = head.trim();
    let Some(name) = head.strip_prefix("ref:").map(str::trim) else {
        return commit(head);
    };
    let common = common_dir(&git);
    if let Ok(text) = fs::read_to_string(common.join(name)).or_else(|_| fs::read_to_string(git.join(name))) {
        return commit(text.trim());
    }
    // A branch that was packed is a line of `packed-refs`: `<commit> <name>`.
    let packed = fs::read_to_string(common.join("packed-refs")).ok()?;
    packed
        .lines()
        .filter_map(|line| line.split_once(' '))
        .find(|(_, packed_name)| *packed_name == name)
        .and_then(|(hash, _)| commit(hash))
}

/// A commit's name: 40 hexadecimal digits, or 64 in a SHA-256 repository.
fn commit(text: &str) -> Option<String> {
    ((text.len() == 40 || text.len() == 64) && text.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| text.to_ascii_lowercase())
}

/// The `origin` remote's URL in a Git config, or else the first remote's, as
/// a source.
fn remote(config: &str) -> Option<String> {
    let mut section = String::new();
    let mut first = None;
    for line in config.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            section = line.trim_matches(|c| c == '[' || c == ']').to_string();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() != "url" || !section.starts_with("remote ") {
            continue;
        }
        let url = normalize(value.trim())?;
        if section == "remote \"origin\"" {
            return Some(url);
        }
        first.get_or_insert(url);
    }
    first
}

/// A Git URL as a source: `https://github.com/x/y.git`,
/// `git@github.com:x/y.git`, and `ssh://git@github.com/x/y` are all
/// `github.com/x/y`.
pub fn normalize(url: &str) -> Option<String> {
    let mut rest = url.trim();
    if let Some((_, after)) = rest.split_once("://") {
        rest = after;
    } else if let Some((host, path)) = rest.split_once(':') {
        // The short form, `user@host:path`. A Windows path like `C:\x` is
        // not a remote.
        if host.len() == 1 || path.starts_with('\\') {
            return None;
        }
        return normalize(&format!("ssh://{host}/{path}"));
    }
    let (host, path) = rest.split_once('/')?;
    let host = host.rsplit('@').next()?.split(':').next()?.to_ascii_lowercase();
    let path = path
        .trim_end_matches('/')
        .trim_end_matches(".git")
        .trim_end_matches('/');
    if host.is_empty() || path.is_empty() {
        return None;
    }
    Some(format!("{host}/{path}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_way_of_writing_a_remote_is_one_source() {
        for url in [
            "https://github.com/Someone/intervals.git",
            "git@github.com:Someone/intervals.git",
            "ssh://git@github.com/Someone/intervals",
            "https://user:token@GitHub.com/Someone/intervals/",
        ] {
            assert_eq!(normalize(url).as_deref(), Some("github.com/Someone/intervals"), "{url}");
        }
        assert_eq!(normalize("C:\\courses\\x"), None);
    }

    #[test]
    fn a_course_in_a_checkout_is_its_remote_and_its_folder() {
        let root = std::env::temp_dir().join(format!("parameter-source-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::create_dir_all(root.join("courses/intervals")).unwrap();
        fs::write(
            root.join(".git/config"),
            "[core]\n\tbare = false\n[remote \"upstream\"]\n\turl = https://github.com/a/b.git\n[remote \"origin\"]\n\turl = git@github.com:someone/music.git\n",
        )
        .unwrap();
        assert_eq!(
            source(&root.join("courses/intervals")),
            "github.com/someone/music/courses/intervals"
        );
        assert_eq!(source(&root), "github.com/someone/music");
        let _ = fs::remove_dir_all(&root);
        // Not in a checkout: the folder itself.
        let alone = std::env::temp_dir().join(format!("parameter-alone-{}", std::process::id()));
        fs::create_dir_all(&alone).unwrap();
        assert_eq!(source(&alone), fs::canonicalize(&alone).unwrap().to_string_lossy());
        let _ = fs::remove_dir_all(&alone);
    }

    #[test]
    fn the_revision_is_the_commit_a_checkout_is_at() {
        let root = std::env::temp_dir().join(format!("parameter-revision-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let git = root.join(".git");
        fs::create_dir_all(git.join("refs/heads")).unwrap();
        fs::create_dir_all(root.join("course")).unwrap();
        let a = "0123456789abcdef0123456789abcdef01234567";
        let b = "89abcdef0123456789abcdef0123456789abcdef";
        // A branch, read from its file.
        fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        fs::write(git.join("refs/heads/main"), format!("{a}\n")).unwrap();
        assert_eq!(revision(&root.join("course")).as_deref(), Some(a));
        // A packed branch.
        fs::remove_file(git.join("refs/heads/main")).unwrap();
        fs::write(
            git.join("packed-refs"),
            format!("# pack-refs with: peeled\n{b} refs/heads/main\n"),
        )
        .unwrap();
        assert_eq!(revision(&root).as_deref(), Some(b));
        // A detached head, as jj leaves one.
        fs::write(git.join("HEAD"), format!("{a}\n")).unwrap();
        assert_eq!(revision(&root).as_deref(), Some(a));
        // A branch with no commit yet.
        fs::write(git.join("HEAD"), "ref: refs/heads/new\n").unwrap();
        assert_eq!(revision(&root), None);
        let _ = fs::remove_dir_all(&root);
        assert_eq!(revision(&std::env::temp_dir().join("parameter-nowhere-at-all")), None);
    }
}
