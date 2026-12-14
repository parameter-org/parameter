//! What a course's Git checkout says about it: the module its remote gives,
//! and the commit it is at.
//!
//! A course names its own module in its manifest. The remote gives the module
//! a course in a checkout usually names: the repository and its folder in it,
//! `github.com/someone/intervals` or
//! `github.com/parameter-org/parameter/examples/intervals`. A new course is
//! given it, and a checker warns when the two differ. The checkout is read
//! with gitoxide, as Git reads it, so no Git program is needed.

use std::fs;
use std::path::{Path, PathBuf};

use gix::remote::Direction;

/// The module the Git remote gives the course in `root`: the remote's
/// address and the course's folder in the repository. `None` outside a
/// checkout with a remote.
pub fn remote_module(root: &Path) -> Option<String> {
    let root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let (checkout, remote) = checkout(&root)?;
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
        return Some(remote);
    }
    Some(format!("{remote}/{inside}"))
}

/// The checkout `root` is in, and its remote as a module: the remote named
/// `origin`, or else the first one the configuration names.
fn checkout(root: &Path) -> Option<(PathBuf, String)> {
    let repository = gix::discover(root).ok()?;
    let checkout = fs::canonicalize(repository.workdir()?).ok()?;
    let config = repository.config_snapshot();
    let mut names: Vec<String> = config
        .plumbing()
        .sections_by_name("remote")?
        .filter_map(|section| section.header().subsection_name().map(|name| name.to_string()))
        .collect();
    names.dedup();
    if let Some(origin) = names.iter().position(|name| name == "origin") {
        names.swap(0, origin);
    }
    let name = names.first()?;
    // The address as Git would fetch from it, with `url.<base>.insteadOf`
    // already applied.
    let remote = repository.find_remote(name.as_str()).ok()?;
    let url = remote.url(Direction::Fetch)?;
    from_url(url).map(|url| (checkout, url))
}

/// The commit the course in `root` is at, when it is in a Git checkout: the
/// version a player records in the log. `None` outside a checkout, or for a
/// branch with no commit yet. Read from the checkout's files, so no Git
/// program is needed.
pub fn revision(root: &Path) -> Option<String> {
    let root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let repository = gix::discover(root).ok()?;
    let head = repository.head().ok()?;
    head.id().map(|id| id.to_string())
}

/// A Git URL as a module: `https://github.com/x/y.git`,
/// `git@github.com:x/y.git`, and `ssh://git@github.com/x/y` are all
/// `github.com/x/y`. A remote that is a folder on this computer gives none.
#[cfg(test)]
fn normalize(url: &str) -> Option<String> {
    from_url(&gix::url::parse(gix::bstr::BStr::new(url.trim())).ok()?)
}

fn from_url(url: &gix::Url) -> Option<String> {
    if url.scheme == gix::url::Scheme::File {
        return None;
    }
    let host = url.host()?.to_ascii_lowercase();
    // `C:\courses\x` is a folder on Windows, though it reads as `host:path`
    // anywhere else.
    if host.len() == 1 {
        return None;
    }
    let path = std::str::from_utf8(&url.path).ok()?;
    let path = path.trim_matches('/').trim_end_matches(".git").trim_end_matches('/');
    if host.is_empty() || path.is_empty() {
        return None;
    }
    Some(format!("{host}/{path}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_way_of_writing_a_remote_is_one_module() {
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

    /// A new, empty repository with `config` added to its configuration.
    fn repository(tag: &str, config: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("parameter-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        gix::init(&root).unwrap();
        let path = root.join(".git/config");
        let mut text = fs::read_to_string(&path).unwrap();
        text.push_str(config);
        fs::write(path, text).unwrap();
        root
    }

    #[test]
    fn a_checkout_gives_its_remote_and_the_folder() {
        let root = repository(
            "source",
            "[remote \"upstream\"]\n\turl = https://github.com/a/b.git\n[remote \"origin\"]\n\turl = git@github.com:someone/music.git\n",
        );
        fs::create_dir_all(root.join("courses/intervals")).unwrap();
        assert_eq!(
            remote_module(&root.join("courses/intervals")).as_deref(),
            Some("github.com/someone/music/courses/intervals")
        );
        assert_eq!(remote_module(&root).as_deref(), Some("github.com/someone/music"));
        let _ = fs::remove_dir_all(&root);
        // Not in a checkout: none.
        let alone = std::env::temp_dir().join(format!("parameter-alone-{}", std::process::id()));
        fs::create_dir_all(&alone).unwrap();
        assert_eq!(remote_module(&alone), None);
        let _ = fs::remove_dir_all(&alone);
    }

    #[test]
    fn the_remote_is_read_as_git_reads_its_configuration() {
        // Without `origin`, the first remote. A quoted address, a comment, and
        // an `insteadOf` rewrite all read as Git reads them.
        let root = repository(
            "config",
            "[url \"https://github.com/\"]\n\tinsteadOf = gh:\n[remote \"mine\"]\n\turl = \"gh:someone/music\" ; my fork\n[remote \"another\"]\n\turl = https://example.org/x/y\n",
        );
        assert_eq!(remote_module(&root).as_deref(), Some("github.com/someone/music"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_revision_is_the_commit_a_checkout_is_at() {
        let root = repository("revision", "");
        let git = root.join(".git");
        fs::create_dir_all(root.join("course")).unwrap();
        let a = "0123456789abcdef0123456789abcdef01234567";
        let b = "89abcdef0123456789abcdef0123456789abcdef";
        // A branch with no commit yet.
        assert_eq!(revision(&root), None);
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
        let _ = fs::remove_dir_all(&root);
        assert_eq!(revision(&std::env::temp_dir().join("parameter-nowhere-at-all")), None);
    }
}
