//! `parameter.toml`: the manifest of a course, and of a workspace that holds
//! several courses.
//!
//! A folder with a `parameter.toml` that has a `[course]` table is a course.
//! One with a `[workspace]` table is a workspace, and its `members` say which
//! folders below it are its courses. One file can have both: a workspace
//! whose root is also a course. This is the shape of `Cargo.toml`, on purpose.

use std::fs;
use std::path::{Path, PathBuf};

use toml::{Table, Value};

use crate::error::{Error, err};
use crate::files::clean;

/// The file that makes a folder a course or a workspace.
pub const MANIFEST: &str = "parameter.toml";
/// The version of the course format this crate reads.
pub const FORMAT: u64 = 4;
/// Where a course's source is when its manifest does not say.
pub const DEFAULT_SRC: &str = "src";

/// The keys a course can take from its workspace with `key.workspace = true`.
const SHARED: [&str; 4] = ["format", "authors", "license", "repository"];

/// The `[course]` table of a course's manifest, with every value a member
/// takes from its workspace already filled in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseManifest {
    /// The course's name: `course`, or `owner/course`. Tools and workspaces
    /// refer to a course by it, and it stays the same wherever the folder is.
    pub name: String,
    pub title: String,
    pub description: String,
    /// The version of the course format the course is written in.
    pub format: u64,
    /// The folder, relative to the course, that holds the course's source.
    pub src: String,
    pub authors: Vec<String>,
    /// The licence of the course's content, ideally an SPDX identifier.
    pub license: Option<String>,
    pub repository: Option<String>,
}

impl CourseManifest {
    /// The part of the name after the owner: `intervals` for
    /// `someone/intervals`.
    pub fn short_name(&self) -> &str {
        self.name.rsplit('/').next().unwrap_or(&self.name)
    }
}

/// A workspace: a folder whose manifest has a `[workspace]` table, and the
/// courses its `members` name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub root: PathBuf,
    /// Each member course's folder, in path order. The root is one when its
    /// manifest also has a `[course]` table.
    pub members: Vec<PathBuf>,
}

/// Where the manifests are, from some folder inside a course or a workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    /// The course the folder is in, if it is in one.
    pub course: Option<PathBuf>,
    /// The workspace the folder is in, if it is in one.
    pub workspace: Option<Workspace>,
}

impl Project {
    /// Find the course and the workspace that `start` is in, by walking up
    /// from it to the nearest `parameter.toml`, the way Cargo finds
    /// `Cargo.toml`.
    pub fn discover(start: &Path) -> Result<Self, Error> {
        let start = fs::canonicalize(start).map_err(|error| err(format!("{}: {error}", start.display())))?;
        let nearest = start
            .ancestors()
            .find(|dir| dir.join(MANIFEST).is_file())
            .ok_or_else(|| {
                err(format!(
                    "there is no {MANIFEST} in {} or any folder above it. Run `parameter new <name>` to start a course, or `parameter init` to make this folder one",
                    start.display()
                ))
            })?;
        let parsed = read(nearest)?;
        let course = parsed.course.is_some().then(|| nearest.to_path_buf());
        let workspace = if parsed.workspace.is_some() {
            Some(Workspace::load(nearest)?)
        } else {
            enclosing_workspace(nearest)?
        };
        Ok(Self { course, workspace })
    }
}

impl Workspace {
    /// Read the workspace whose root is `root`, and find its members.
    pub fn load(root: &Path) -> Result<Self, Error> {
        let root = fs::canonicalize(root).map_err(|error| err(format!("{}: {error}", root.display())))?;
        let parsed = read(&root)?;
        let workspace = parsed
            .workspace
            .ok_or_else(|| err(format!("{} has no [workspace] table", root.join(MANIFEST).display())))?;
        let mut members = Vec::new();
        if parsed.course.is_some() {
            members.push(root.clone());
        }
        for pattern in &workspace.members {
            let found = expand(&root, pattern)?;
            if !pattern.contains('*') && found.is_empty() {
                return Err(err(format!(
                    "workspace member `{pattern}` has no {MANIFEST} with a [course] table"
                )));
            }
            members.extend(found);
        }
        members.sort();
        members.dedup();
        Ok(Self { root, members })
    }
}

/// Read the manifest of the course in `root`, filling in what it takes from
/// its workspace.
pub fn load_course(root: &Path) -> Result<CourseManifest, Error> {
    let parsed = read(root)?;
    let course = parsed.course.ok_or_else(|| match parsed.workspace {
        Some(_) => err(format!(
            "{MANIFEST} has a [workspace] table and no [course] table: this folder is a workspace. Name a member course, or add a [course] table"
        )),
        None => err(format!("{MANIFEST} has no [course] table")),
    })?;
    let shared = if course.inherits() {
        let from_here = parsed.workspace.map(|workspace| workspace.shared);
        match from_here {
            Some(shared) => shared,
            None => {
                let workspace = enclosing_workspace(root)?.ok_or_else(|| {
                    err(format!(
                        "{MANIFEST} takes `{}` from its workspace, and no workspace above this folder lists it as a member",
                        course.first_inherited()
                    ))
                })?;
                read(&workspace.root)?
                    .workspace
                    .map(|workspace| workspace.shared)
                    .unwrap_or_default()
            }
        }
    } else {
        Shared::default()
    };
    course.resolve(&shared)
}

/// The workspace above `course_dir` that lists it as a member, if any.
fn enclosing_workspace(course_dir: &Path) -> Result<Option<Workspace>, Error> {
    let course_dir = fs::canonicalize(course_dir).map_err(|error| err(error.to_string()))?;
    for dir in course_dir.ancestors().skip(1) {
        if !dir.join(MANIFEST).is_file() {
            continue;
        }
        if read(dir)?.workspace.is_none() {
            continue;
        }
        let workspace = Workspace::load(dir)?;
        if workspace.members.contains(&course_dir) {
            return Ok(Some(workspace));
        }
    }
    Ok(None)
}

/// The folders below `root` that `pattern` names and that hold a course. A
/// part of the pattern may use `*` for any run of characters, as in
/// `courses/*`. A folder that matches and holds no course is passed over.
fn expand(root: &Path, pattern: &str) -> Result<Vec<PathBuf>, Error> {
    let cleaned = clean(pattern).ok_or_else(|| {
        err(format!(
            "workspace member `{pattern}` is not a folder inside the workspace"
        ))
    })?;
    let mut found = vec![root.to_path_buf()];
    for part in cleaned.split('/') {
        let mut next = Vec::new();
        for dir in &found {
            if !part.contains('*') {
                let child = dir.join(part);
                if child.is_dir() {
                    next.push(child);
                }
                continue;
            }
            let Ok(entries) = fs::read_dir(dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name();
                let Some(name) = name.to_str() else {
                    continue;
                };
                if !name.starts_with('.') && entry.path().is_dir() && wildcard(part, name) {
                    next.push(entry.path());
                }
            }
        }
        found = next;
    }
    Ok(found
        .into_iter()
        .filter(|dir| read(dir).is_ok_and(|parsed| parsed.course.is_some()))
        .collect())
}

/// Whether `name` matches `pattern`, where `*` is any run of characters.
fn wildcard(pattern: &str, name: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if !name.starts_with(first) || name.len() < first.len() + last.len() || !name.ends_with(last) {
        return false;
    }
    let mut rest = &name[first.len()..name.len() - last.len()];
    for middle in &parts[1..parts.len() - 1] {
        match rest.find(middle) {
            Some(at) => rest = &rest[at + middle.len()..],
            None => return false,
        }
    }
    true
}

// What a manifest says, before a course's values are taken from its workspace.

/// A value a course gives, or takes from its workspace.
#[derive(Debug, Clone)]
enum Field<T> {
    Given(T),
    Inherited,
}

#[derive(Debug, Default)]
struct Parsed {
    course: Option<RawCourse>,
    workspace: Option<RawWorkspace>,
}

#[derive(Debug)]
struct RawCourse {
    name: Option<String>,
    title: Option<String>,
    description: Option<String>,
    src: Option<String>,
    format: Option<Field<u64>>,
    authors: Option<Field<Vec<String>>>,
    license: Option<Field<String>>,
    repository: Option<Field<String>>,
}

#[derive(Debug)]
struct RawWorkspace {
    members: Vec<String>,
    shared: Shared,
}

/// The values in `[workspace.course]`, which members can take.
#[derive(Debug, Clone, Default)]
struct Shared {
    format: Option<u64>,
    authors: Option<Vec<String>>,
    license: Option<String>,
    repository: Option<String>,
}

fn read(dir: &Path) -> Result<Parsed, Error> {
    let path = dir.join(MANIFEST);
    if !path.is_file() {
        return Err(err(format!("{MANIFEST} is missing")));
    }
    let text = fs::read_to_string(&path).map_err(|error| err(format!("{MANIFEST} could not be read: {error}")))?;
    parse(&text)
}

fn parse(text: &str) -> Result<Parsed, Error> {
    let mut table: Table = text
        .parse()
        .map_err(|error: toml::de::Error| err(format!("{MANIFEST} is not TOML: {}", error.message())))?;
    let course = match table.remove("course") {
        Some(value) => Some(parse_course(into_table(value, "[course]")?)?),
        None => None,
    };
    let workspace = match table.remove("workspace") {
        Some(value) => Some(parse_workspace(into_table(value, "[workspace]")?)?),
        None => None,
    };
    if let Some(key) = table.keys().next() {
        return Err(err(format!(
            "{MANIFEST} has `{key}`, which is not a table a manifest can have. It can have [course] and [workspace]"
        )));
    }
    if course.is_none() && workspace.is_none() {
        return Err(err(format!(
            "{MANIFEST} has neither a [course] nor a [workspace] table"
        )));
    }
    Ok(Parsed { course, workspace })
}

fn parse_course(mut table: Table) -> Result<RawCourse, Error> {
    let course = RawCourse {
        name: take_string(&mut table, "course", "name")?,
        title: take_string(&mut table, "course", "title")?,
        description: take_string(&mut table, "course", "description")?,
        src: take_string(&mut table, "course", "src")?,
        format: take_field(&mut table, "format", |value| {
            value.as_integer().and_then(|n| u64::try_from(n).ok())
        })?,
        authors: take_field(&mut table, "authors", strings)?,
        license: take_field(&mut table, "license", |value| value.as_str().map(str::to_string))?,
        repository: take_field(&mut table, "repository", |value| value.as_str().map(str::to_string))?,
    };
    no_more(
        &table,
        "[course]",
        &[
            "name",
            "title",
            "description",
            "format",
            "src",
            "authors",
            "license",
            "repository",
        ],
    )?;
    Ok(course)
}

fn parse_workspace(mut table: Table) -> Result<RawWorkspace, Error> {
    let members = match table.remove("members") {
        Some(value) => strings(&value).ok_or_else(|| err("`members` in [workspace] is not a list of folders"))?,
        None => Vec::new(),
    };
    let shared = match table.remove("course") {
        Some(value) => {
            let mut shared = into_table(value, "[workspace.course]")?;
            let parsed = Shared {
                format: take_value(&mut shared, "workspace.course", "format", |value| {
                    value.as_integer().and_then(|n| u64::try_from(n).ok())
                })?,
                authors: take_value(&mut shared, "workspace.course", "authors", strings)?,
                license: take_string(&mut shared, "workspace.course", "license")?,
                repository: take_string(&mut shared, "workspace.course", "repository")?,
            };
            no_more(&shared, "[workspace.course]", &SHARED)?;
            parsed
        }
        None => Shared::default(),
    };
    no_more(&table, "[workspace]", &["members", "course"])?;
    Ok(RawWorkspace { members, shared })
}

fn into_table(value: Value, name: &str) -> Result<Table, Error> {
    match value {
        Value::Table(table) => Ok(table),
        _ => Err(err(format!("{name} in {MANIFEST} is not a table"))),
    }
}

fn strings(value: &Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|item| item.as_str().map(str::to_string))
        .collect()
}

fn take_string(table: &mut Table, section: &str, key: &str) -> Result<Option<String>, Error> {
    take_value(table, section, key, |value| value.as_str().map(str::to_string))
}

fn take_value<T>(
    table: &mut Table,
    section: &str,
    key: &str,
    read: impl Fn(&Value) -> Option<T>,
) -> Result<Option<T>, Error> {
    match table.remove(key) {
        None => Ok(None),
        Some(value) => read(&value)
            .map(Some)
            .ok_or_else(|| err(format!("`{key}` in [{section}] is not {}", expected(key)))),
    }
}

/// A key of `[course]` that may be `key.workspace = true` instead of a value.
fn take_field<T>(table: &mut Table, key: &str, read: impl Fn(&Value) -> Option<T>) -> Result<Option<Field<T>>, Error> {
    let Some(value) = table.remove(key) else {
        return Ok(None);
    };
    if let Value::Table(inner) = &value {
        if inner.len() == 1 && inner.get("workspace").and_then(Value::as_bool) == Some(true) {
            return Ok(Some(Field::Inherited));
        }
        return Err(err(format!(
            "`{key}` in [course] is a table. Write a value, or `{key}.workspace = true` to take it from the workspace"
        )));
    }
    read(&value)
        .map(|found| Some(Field::Given(found)))
        .ok_or_else(|| err(format!("`{key}` in [course] is not {}", expected(key))))
}

fn expected(key: &str) -> &'static str {
    match key {
        "format" => "a whole number",
        "authors" | "members" => "a list of strings",
        _ => "a string",
    }
}

fn no_more(table: &Table, name: &str, known: &[&str]) -> Result<(), Error> {
    match table.keys().next() {
        None => Ok(()),
        Some(key) => {
            let hint = if name == "[course]" && SHARED.contains(&key.as_str()) {
                String::new()
            } else {
                format!(
                    " It can have {}",
                    known.iter().map(|k| format!("`{k}`")).collect::<Vec<_>>().join(", ")
                )
            };
            Err(err(format!(
                "{name} in {MANIFEST} has `{key}`, which is not a key it can have.{hint}"
            )))
        }
    }
}

impl RawCourse {
    fn inherits(&self) -> bool {
        matches!(self.format, Some(Field::Inherited))
            || matches!(self.authors, Some(Field::Inherited))
            || matches!(self.license, Some(Field::Inherited))
            || matches!(self.repository, Some(Field::Inherited))
    }

    fn first_inherited(&self) -> &'static str {
        if matches!(self.format, Some(Field::Inherited)) {
            "format"
        } else if matches!(self.authors, Some(Field::Inherited)) {
            "authors"
        } else if matches!(self.license, Some(Field::Inherited)) {
            "license"
        } else {
            "repository"
        }
    }

    fn resolve(self, shared: &Shared) -> Result<CourseManifest, Error> {
        fn take<T: Clone>(field: Option<Field<T>>, shared: &Option<T>, key: &str) -> Result<Option<T>, Error> {
            match field {
                None => Ok(None),
                Some(Field::Given(value)) => Ok(Some(value)),
                Some(Field::Inherited) => shared.clone().map(Some).ok_or_else(|| {
                    err(format!(
                        "`{key}.workspace = true`, and the workspace's [workspace.course] does not set `{key}`"
                    ))
                }),
            }
        }
        let name = self
            .name
            .ok_or_else(|| err("[course] has no `name`. Give it one, such as `name = \"someone/intervals\"`"))?;
        if !valid_name(&name) {
            return Err(err(format!(
                "`name` is `{name}`. A name is lowercase letters, digits, and `-`, with an optional owner and a `/` in front, as in `someone/intervals`"
            )));
        }
        let title = self.title.map(|title| title.trim().to_string()).unwrap_or_default();
        if title.is_empty() {
            return Err(err("[course] has no `title`, or it is blank"));
        }
        let format = take(self.format, &shared.format, "format")?.ok_or_else(|| {
            err(format!(
                "[course] has no `format`. This version of Parameter reads `format = {FORMAT}`"
            ))
        })?;
        if format != FORMAT {
            return Err(err(format!(
                "the course is in format {format}, and this version of Parameter reads format {FORMAT}"
            )));
        }
        let src = self.src.unwrap_or_else(|| DEFAULT_SRC.to_string());
        let src = clean(&src).filter(|clean| !clean.is_empty()).ok_or_else(|| {
            err(format!(
                "`src` is `{src}`. It is a folder inside the course, such as `src`"
            ))
        })?;
        let optional = |value: Option<String>| {
            value
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty())
        };
        Ok(CourseManifest {
            name,
            title,
            description: self.description.unwrap_or_default().trim().to_string(),
            format,
            src,
            authors: take(self.authors, &shared.authors, "authors")?.unwrap_or_default(),
            license: optional(take(self.license, &shared.license, "license")?),
            repository: optional(take(self.repository, &shared.repository, "repository")?),
        })
    }
}

/// `course` or `owner/course`, each part lowercase letters, digits, and `-`.
pub fn valid_name(name: &str) -> bool {
    let parts: Vec<&str> = name.split('/').collect();
    parts.len() <= 2
        && parts.iter().all(|part| {
            !part.is_empty()
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("parameter-manifest-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn write(dir: &Path, text: &str) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join(MANIFEST), text).unwrap();
    }

    #[test]
    fn a_course_manifest_names_the_course_and_defaults_its_source() {
        let root = folder("course");
        write(
            &root,
            "[course]\nname = \"someone/sums\"\ntitle = \" Sums \"\nformat = 4\n",
        );
        let manifest = load_course(&root).unwrap();
        assert_eq!(manifest.name, "someone/sums");
        assert_eq!(manifest.short_name(), "sums");
        assert_eq!(manifest.title, "Sums");
        assert_eq!(manifest.src, "src");
        assert!(manifest.authors.is_empty() && manifest.license.is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_bad_manifest_says_what_is_wrong() {
        let root = folder("bad");
        for (text, wanted) in [
            ("format = 4\n", "not a table a manifest can have"),
            ("[course]\ntitle = \"T\"\nformat = 4\n", "no `name`"),
            ("[course]\nname = \"Sums\"\ntitle = \"T\"\nformat = 4\n", "lowercase"),
            ("[course]\nname = \"a/b/c\"\ntitle = \"T\"\nformat = 4\n", "lowercase"),
            ("[course]\nname = \"sums\"\ntitle = \" \"\nformat = 4\n", "no `title`"),
            ("[course]\nname = \"sums\"\ntitle = \"T\"\n", "no `format`"),
            ("[course]\nname = \"sums\"\ntitle = \"T\"\nformat = 3\n", "format 3"),
            (
                "[course]\nname = \"sums\"\ntitle = \"T\"\nformat = 4\nid = \"x\"\n",
                "`id`",
            ),
            (
                "[course]\nname = \"sums\"\ntitle = \"T\"\nformat = 4\nsrc = \"../x\"\n",
                "inside the course",
            ),
            (
                "[course]\nname = \"sums\"\ntitle = \"T\"\nformat = \"4\"\n",
                "whole number",
            ),
            (
                "[course]\nname = \"sums\"\ntitle = \"T\"\nformat = 4\nlicense.workspace = true\n",
                "no workspace above",
            ),
            ("[workspace]\nmembers = []\n", "this folder is a workspace"),
        ] {
            write(&root, text);
            let message = load_course(&root).unwrap_err().message;
            assert!(message.contains(wanted), "{text}: {message}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_workspace_finds_its_members_and_shares_values_with_them() {
        let root = folder("workspace");
        write(
            &root,
            "[workspace]\nmembers = [\"courses/*\", \"extra\"]\n\n[workspace.course]\nformat = 4\nlicense = \"CC-BY-4.0\"\nauthors = [\"Sam\"]\n",
        );
        let member = |dir: &str, name: &str| {
            write(
                &root.join(dir),
                &format!(
                    "[course]\nname = \"{name}\"\ntitle = \"T\"\nformat.workspace = true\nlicense.workspace = true\nauthors = [\"Own\"]\n"
                ),
            );
        };
        member("courses/alpha", "team/alpha");
        member("courses/beta", "team/beta");
        member("extra", "extra");
        // A folder the glob matches with no course in it is passed over.
        fs::create_dir_all(root.join("courses/shared")).unwrap();

        let workspace = Workspace::load(&root).unwrap();
        let names: Vec<String> = workspace
            .members
            .iter()
            .map(|dir| dir.strip_prefix(&workspace.root).unwrap().display().to_string())
            .collect();
        assert_eq!(names, vec!["courses/alpha", "courses/beta", "extra"]);

        let alpha = load_course(&root.join("courses/alpha")).unwrap();
        assert_eq!(alpha.license.as_deref(), Some("CC-BY-4.0"));
        assert_eq!(alpha.authors, vec!["Own"]);

        // From inside a member, the course and its workspace are both found.
        fs::create_dir_all(root.join("courses/alpha/src/deep")).unwrap();
        let found = Project::discover(&root.join("courses/alpha/src/deep")).unwrap();
        assert_eq!(
            found.course,
            Some(fs::canonicalize(root.join("courses/alpha")).unwrap())
        );
        assert_eq!(found.workspace.unwrap().members.len(), 3);
        let found = Project::discover(&root).unwrap();
        assert_eq!(found.course, None);

        // A named member that is not there is an error. A glob that finds none is not.
        write(&root, "[workspace]\nmembers = [\"missing\", \"nothing/*\"]\n");
        assert!(Workspace::load(&root).unwrap_err().message.contains("`missing`"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_wildcard_matches_any_run_of_characters() {
        assert!(wildcard("*", "anything"));
        assert!(wildcard("course-*", "course-one"));
        assert!(!wildcard("course-*", "other"));
        assert!(wildcard("a*b*c", "aXXbYYc"));
        assert!(!wildcard("a*b*c", "acb"));
    }
}
