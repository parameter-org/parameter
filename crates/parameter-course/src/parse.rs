//! The records of a course: `course.toml`, a topic file, and a question file.
//!
//! A topic and a question are each one `.mdx` file. The file starts with a
//! TOML header between two `+++` lines, and the rest is the body. The header
//! is everything this library needs. The body is MDX, which the app renders
//! and this library does not parse.

use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::error::{Error, err};

/// The file that makes a directory a topic, and holds its lesson.
pub const TOPIC_FILE: &str = "topic.mdx";
/// The file that makes a folder below a topic a question.
pub const QUESTION_FILE: &str = "question.mdx";

/// What a course file may import besides its own files: the app's module,
/// and React, which the app provides.
pub const APP_MODULES: [&str; 2] = ["parameter", "react"];
/// The module compiled JSX imports. A course never writes this import.
pub const JSX_RUNTIME: &str = "react/jsx-runtime";
/// The course root, for a link that does not depend on where it is written.
pub const COURSE_PREFIX: &str = "@course/";
/// The extensions tried, in order, for an import that names no extension.
pub const SOURCE_EXTENSIONS: [&str; 4] = ["tsx", "ts", "jsx", "js"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseFile {
    /// A name for the course that stays the same wherever its folder is.
    /// The app keeps the learner's progress under it.
    pub id: Option<String>,
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Topic {
    /// The topic's name: its path under `topics/`, with order numbers removed.
    pub id: String,
    /// The topic's directory, relative to the course, as it is on disk.
    pub dir: String,
    /// The order numbers on the path, outermost first. A directory with no
    /// number sorts after its numbered siblings.
    pub order: Vec<u32>,
    /// Names this topic used to have. An attempt logged under one still counts.
    pub aliases: Vec<String>,
    pub title: String,
    pub requires: Vec<String>,
    /// Earlier topics a recall here also reviews.
    pub practice: Vec<String>,
    /// The lesson: the MDX body of the topic file.
    pub lesson: String,
}

impl Topic {
    /// The course path of the topic file, which holds the lesson.
    pub fn lesson_path(&self) -> String {
        format!("{}/{TOPIC_FILE}", self.dir)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    /// The question's name: its topic's name, then its path under the topic.
    /// The log stores it.
    pub id: String,
    /// The question's file, relative to the course, as it is on disk.
    pub file: String,
    /// The MDX body of the question file.
    pub prompt: String,
    pub check: Check,
}

/// How a question is graded. [`crate::check`] says what each kind means.
#[derive(Debug, Clone, PartialEq)]
pub enum Check {
    /// The app shows a text field and compares the reply to `accept`.
    Exact { accept: Vec<String> },
    /// The app shows one button per choice.
    Choice { choices: Vec<String>, answer: String },
    /// The person writes an answer, sees the criterion, and rates it.
    SelfRate { criterion: String },
    /// A component in the body reports the rating.
    Custom,
}

const COURSE_FORMAT: u64 = 3;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CourseToml {
    format: u64,
    #[serde(default)]
    id: Option<String>,
    title: String,
    #[serde(default)]
    description: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct TopicToml {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    aliases: Vec<String>,
    #[serde(default)]
    requires: Vec<String>,
    /// Names of earlier topics that every question here exercises.
    #[serde(default)]
    practice: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct QuestionToml {
    check: CheckToml,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckToml {
    kind: String,
    #[serde(default)]
    accept: Option<Vec<String>>,
    #[serde(default)]
    choices: Option<Vec<String>>,
    #[serde(default)]
    answer: Option<String>,
    #[serde(default)]
    criterion: Option<String>,
}

/// Read `course.toml`. The only supported format is 3.
pub fn load_course(root: &Path) -> Result<CourseFile, Error> {
    let path = root.join("course.toml");
    if !path.is_file() {
        return Err(err("course.toml is missing"));
    }
    let text = fs::read_to_string(&path).map_err(|error| err(error.to_string()))?;
    let parsed: CourseToml =
        toml::from_str(&text).map_err(|error| err(format!("course.toml is not a course record: {error}")))?;
    if parsed.format != COURSE_FORMAT {
        return Err(err(format!(
            "course.toml format {} is not supported; this app reads format {COURSE_FORMAT}",
            parsed.format
        )));
    }
    let title = parsed.title.trim().to_string();
    if title.is_empty() {
        return Err(err("course.toml has an empty title"));
    }
    if let Some(id) = &parsed.id {
        let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/');
        if !valid_id(id) || !id.chars().all(plain) {
            return Err(err(
                "course.toml has an unusable id. Use letters, digits, `-`, `_`, `.`, and `/`, as in `someone/intervals`",
            ));
        }
    }
    Ok(CourseFile {
        id: parsed.id,
        title,
        description: parsed.description.trim().to_string(),
    })
}

/// Split a file into its TOML header and its body.
///
/// The header is the lines between a first line of `+++` and the next line of
/// `+++`. A file that does not start with `+++` has an empty header.
pub fn split_header(text: &str) -> Result<(&str, &str), Error> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let Some(rest) = text.strip_prefix("+++\n").or_else(|| text.strip_prefix("+++\r\n")) else {
        return Ok(("", text));
    };
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "+++" {
            return Ok((&rest[..offset], &rest[offset + line.len()..]));
        }
        offset += line.len();
    }
    Err(err("the header opens with `+++` and never closes"))
}

/// Read a topic file. `id` is the topic's name.
pub fn load_topic(id: &str, text: &str) -> Result<Topic, Error> {
    let (header, body) = split_header(text).map_err(|error| err(format!("topic `{id}`: {error}")))?;
    let parsed: TopicToml = toml::from_str(header)
        .map_err(|error| err(format!("topic `{id}` has a header that is not a topic record: {error}")))?;
    let mut aliases = Vec::new();
    for alias in parsed.aliases {
        if !valid_id(&alias) {
            return Err(err(format!("topic `{id}` has an unusable alias")));
        }
        if alias == id || aliases.contains(&alias) {
            return Err(err(format!("topic `{id}` lists alias `{alias}` twice")));
        }
        aliases.push(alias);
    }
    let mut requires = Vec::new();
    for req in parsed.requires {
        let req = req.trim();
        if !valid_id(req) {
            return Err(err(format!("topic `{id}` has an unusable prerequisite")));
        }
        if requires.iter().any(|existing: &String| existing == req) {
            return Err(err(format!("topic `{id}` requires `{req}` twice")));
        }
        requires.push(req.to_string());
    }
    let mut practice = Vec::new();
    for earlier in parsed.practice {
        let earlier = earlier.trim();
        if !valid_id(earlier) {
            return Err(err(format!("topic `{id}` has an unusable practice line")));
        }
        if practice.iter().any(|existing: &String| existing == earlier) {
            return Err(err(format!("topic `{id}` practices `{earlier}` twice")));
        }
        practice.push(earlier.to_string());
    }
    let title = parsed
        .title
        .map(|title| title.trim().to_string())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| id.to_string());
    Ok(Topic {
        id: id.to_string(),
        dir: String::new(),
        order: Vec::new(),
        aliases,
        title,
        requires,
        practice,
        lesson: body.trim().to_string(),
    })
}

/// A question record and every problem in it.
///
/// `problems` is empty when the file is usable. `file` is set whenever the
/// check itself could be built, including when a stray field is also present,
/// so the pass can keep looking.
pub struct QuestionRead {
    pub file: Option<Question>,
    pub problems: Vec<String>,
}

/// Read a question file without stopping at the first problem. `id` is the
/// question's name.
pub fn read_question(id: &str, text: &str) -> QuestionRead {
    let failed = |problem: String| QuestionRead {
        file: None,
        problems: vec![problem],
    };
    let (header, body) = match split_header(text) {
        Ok(parts) => parts,
        Err(error) => return failed(format!("question `{id}`: {error}")),
    };
    if header.trim().is_empty() {
        return failed(format!(
            "question `{id}` has no header. A question starts with `+++`, a `[check]` table, and `+++`"
        ));
    }
    let parsed: QuestionToml = match toml::from_str(header) {
        Ok(parsed) => parsed,
        Err(error) => {
            return failed(format!(
                "question `{id}` has a header that is not a question record: {error}"
            ));
        }
    };
    let (check, mut problems) = read_check(id, parsed.check);
    let prompt = body.trim().to_string();
    if prompt.is_empty() {
        problems.push(format!("question `{id}` has no prompt below its header"));
    }
    let file = check.map(|check| Question {
        id: id.to_string(),
        file: String::new(),
        prompt,
        check,
    });
    QuestionRead { file, problems }
}

fn read_check(id: &str, check: CheckToml) -> (Option<Check>, Vec<String>) {
    let kind = check.kind.as_str();
    match kind {
        "exact" => {
            let mut problems = stray_check_fields(id, kind, &check, &["accept"]);
            let accept = check.accept.unwrap_or_default();
            if accept.is_empty() {
                problems.push(format!("question `{id}` has no accepted answer"));
                return (None, problems);
            }
            (Some(Check::Exact { accept }), problems)
        }
        "choice" => {
            let mut problems = stray_check_fields(id, kind, &check, &["choices", "answer"]);
            let choices = check.choices.unwrap_or_default();
            let answer = check.answer.unwrap_or_default();
            if choices.len() < 2 || answer.is_empty() || !choices.iter().any(|choice| choice == &answer) {
                problems.push(format!(
                    "question `{id}` needs at least two choices and an answer that is one of them"
                ));
                return (None, problems);
            }
            (Some(Check::Choice { choices, answer }), problems)
        }
        "self" => {
            let mut problems = stray_check_fields(id, kind, &check, &["criterion"]);
            let criterion = check.criterion.unwrap_or_default().trim().to_string();
            if criterion.is_empty() {
                problems.push(format!("question `{id}` has no criterion"));
                return (None, problems);
            }
            (Some(Check::SelfRate { criterion }), problems)
        }
        "custom" => (Some(Check::Custom), stray_check_fields(id, kind, &check, &[])),
        _ => (
            None,
            vec![format!(
                "question `{id}` needs check kind exact, choice, self, or custom"
            )],
        ),
    }
}

fn stray_check_fields(id: &str, kind: &str, check: &CheckToml, allowed: &[&str]) -> Vec<String> {
    let present = [
        ("accept", check.accept.is_some()),
        ("choices", check.choices.is_some()),
        ("answer", check.answer.is_some()),
        ("criterion", check.criterion.is_some()),
    ];
    present
        .into_iter()
        .filter(|(name, set)| *set && !allowed.contains(name))
        .map(|(name, _)| format!("question `{id}` check {kind} does not use `{name}`"))
        .collect()
}

/// What a body refers to outside itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reference {
    /// The specifier of an `import` line.
    Import(String),
    /// A Markdown image whose address is not a web address.
    Image { address: String, described: bool },
    /// A tag written with a plain path, `src="clip.mp3"`.
    Source(String),
}

/// The imports and local images of an MDX body, in order. Lines inside a
/// fenced code block are skipped. This reads lines, not MDX: it finds an
/// `import` that starts a line, an image written as `![alt](address)`, and
/// a tag whose `src` is a quoted path.
pub fn references(body: &str) -> Vec<Reference> {
    let mut found = Vec::new();
    let mut fenced = false;
    for line in body.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if line.starts_with("import ") || line.starts_with("import\"") || line.starts_with("import'") {
            if let Some(specifier) = last_quoted(line) {
                found.push(Reference::Import(specifier));
            }
            continue;
        }
        let mut rest = line;
        while let Some(start) = rest.find("![") {
            rest = &rest[start + 2..];
            let Some(close) = rest.find("](") else {
                break;
            };
            let described = !rest[..close].trim().is_empty();
            let after = &rest[close + 2..];
            let Some(end) = after.find(')') else {
                break;
            };
            let address = after[..end].split_whitespace().next().unwrap_or("");
            if !address.is_empty() && !address.contains("://") && !address.starts_with("data:") {
                found.push(Reference::Image {
                    address: address.to_string(),
                    described,
                });
            }
            rest = &after[end + 1..];
        }
        for (at, _) in line.match_indices("src=") {
            // Not in a code span, where it is only being shown.
            if line[..at].matches('`').count() % 2 == 1 {
                continue;
            }
            let after = &line[at + 4..];
            let Some(quote) = after.chars().next().filter(|c| *c == '"' || *c == '\'') else {
                continue;
            };
            let Some(end) = after[1..].find(quote) else {
                continue;
            };
            let address = &after[1..=end];
            if !address.is_empty() && !address.contains("://") && !address.starts_with("data:") {
                found.push(Reference::Source(address.to_string()));
            }
        }
    }
    found
}

/// The last quoted string on a line: the specifier of an import.
fn last_quoted(line: &str) -> Option<String> {
    let line = line.trim_end().trim_end_matches(';').trim_end();
    let quote = line.chars().last().filter(|c| *c == '"' || *c == '\'')?;
    let inner = &line[..line.len() - 1];
    let start = inner.rfind(quote)?;
    Some(inner[start + 1..].to_string())
}

/// A file or directory name, split into its order number and its name.
/// `02-one-step` is `(Some(2), "one-step")`. A name with no number, or that
/// is only a number, is itself: `01` stays `01`.
pub fn ordered_name(name: &str) -> (Option<u32>, &str) {
    let digits = name.chars().take_while(char::is_ascii_digit).count();
    let rest = &name[digits..];
    let Some(stripped) = rest.strip_prefix('-').or_else(|| rest.strip_prefix('_')) else {
        return (None, name);
    };
    match (digits > 0 && !stripped.is_empty(), name[..digits].parse()) {
        (true, Ok(number)) => (Some(number), stripped),
        _ => (None, name),
    }
}

pub fn valid_id(id: &str) -> bool {
    if id.is_empty() || id.starts_with('/') || id.ends_with('/') {
        return false;
    }
    id.split('/').all(|part| {
        !part.is_empty()
            && part != "."
            && part != ".."
            && !part.contains('\\')
            && !part.chars().any(|c| c.is_whitespace() || c == ':')
    })
}

pub fn equivalent(given: &str, expected: &str) -> bool {
    let given = normalize_answer(given);
    let expected = normalize_answer(expected);
    if given.is_empty() {
        return false;
    }
    if given == expected {
        return true;
    }
    expected
        .split_once('=')
        .is_some_and(|(_, rhs)| !rhs.is_empty() && given == rhs)
}

fn normalize_answer(value: &str) -> String {
    let mut out = String::new();
    for ch in value.trim().chars() {
        if ch.is_whitespace() {
            continue;
        }
        let mapped = match ch {
            '−' | '–' | '—' => '-',
            '×' => '*',
            '÷' => '/',
            other => other.to_ascii_lowercase(),
        };
        out.push(mapped);
    }
    while out.ends_with('.') {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_header_is_split_from_its_body() {
        assert_eq!(split_header("+++\na = 1\n+++\nBody\n").unwrap(), ("a = 1\n", "Body\n"));
        assert_eq!(split_header("Body only\n").unwrap(), ("", "Body only\n"));
        assert_eq!(split_header("+++\n+++\n").unwrap(), ("", ""));
        assert!(split_header("+++\na = 1\nBody\n").is_err());
    }

    #[test]
    fn a_topic_keeps_its_edges_and_its_lesson() {
        let parsed = load_topic(
            "one-step",
            "+++\ntitle = \" One step \"\naliases = [\"single-step\"]\nrequires = [\"equality\", \"integers\"]\npractice = [\"equality\"]\n+++\n\nUndo it.\n",
        )
        .unwrap();
        assert_eq!(parsed.title, "One step");
        assert_eq!(parsed.aliases, vec!["single-step"]);
        assert_eq!(parsed.requires, vec!["equality", "integers"]);
        assert_eq!(parsed.practice, vec!["equality"]);
        assert_eq!(parsed.lesson, "Undo it.");

        let bare = load_topic("integers", "Add them.\n").unwrap();
        assert_eq!(bare.title, "integers");
        assert!(bare.requires.is_empty());

        for refused in [
            "practice = { equality = \"most\" }",
            "practice = [\"equality\", \"equality\"]",
            "aliases = [\"one-step\"]",
            "aliases = [\"a b\"]",
            "requires = [\"equality\", \"equality\"]",
            "uuid = \"00000000-0000-4000-8000-0000000000c1\"",
            "lesson = \"lesson.md\"",
        ] {
            let text = format!("+++\n{refused}\n+++\nUndo it.\n");
            assert!(load_topic("one-step", &text).is_err(), "{refused}");
        }
    }

    fn question(text: &str) -> Result<Question, String> {
        let read = read_question("equality/01", text);
        match read.problems.first() {
            Some(problem) => Err(problem.clone()),
            None => read.file.ok_or_else(|| "no file".to_string()),
        }
    }

    #[test]
    fn exact_choice_self_and_custom() {
        let exact =
            question("+++\n[check]\nkind = \"exact\"\naccept = [\"5\", \"x = 5\"]\n+++\nWhat is −3 + 8?\n").unwrap();
        assert_eq!(exact.prompt, "What is −3 + 8?");
        match exact.check {
            Check::Exact { accept } => {
                assert!(equivalent("5", &accept[0]));
                assert!(equivalent("5", "x = 5"));
                assert!(equivalent("−5", "-5"));
            }
            other => panic!("expected exact, got {other:?}"),
        }

        let choice = question(
            "+++\n[check]\nkind = \"choice\"\nchoices = [\"5\", \"-5\"]\nanswer = \"-5\"\n+++\nWhat is 4 + −9?\n",
        )
        .unwrap();
        assert!(matches!(choice.check, Check::Choice { .. }));

        let rated = question(
            "+++\n[check]\nkind = \"self\"\ncriterion = \"Both sides are the same number.\"\n+++\nSay what an equation claims.\n",
        )
        .unwrap();
        assert_eq!(
            rated.check,
            Check::SelfRate {
                criterion: "Both sides are the same number.".to_string()
            }
        );

        let custom =
            question("+++\n[check]\nkind = \"custom\"\n+++\nimport Ear from \"@course/Ear\"\n\n<Ear />\n").unwrap();
        assert_eq!(custom.check, Check::Custom);

        assert!(
            question("+++\n[check]\nkind = \"choice\"\nchoices = [\"5\", \"-5\"]\nanswer = \"-5\"\naccept = [\"5\"]\n+++\nWhich?\n")
                .unwrap_err()
                .contains("does not use `accept`")
        );
        assert!(
            question("+++\n[check]\nkind = \"custom\"\naccept = [\"5\"]\n+++\n<Ear />\n")
                .unwrap_err()
                .contains("does not use `accept`")
        );
        assert!(question("What is 2 + 3?\n").unwrap_err().contains("has no header"));
        assert!(
            question("+++\n[check]\nkind = \"exact\"\naccept = [\"5\"]\n+++\n\n")
                .unwrap_err()
                .contains("has no prompt")
        );
        assert!(
            question("+++\n[check]\nkind = \"page\"\n+++\nTap.\n")
                .unwrap_err()
                .contains("exact, choice, self, or custom")
        );
        assert!(question("+++\nprompt = \"Old\"\n[check]\nkind = \"exact\"\naccept = [\"5\"]\n+++\nNew\n").is_err());
    }

    #[test]
    fn imports_and_images_are_found_outside_code() {
        let body = "import Tuner from \"./Tuner\"\nimport { useAttempt } from 'parameter';\n\nA fifth.\n\n![String](./string.svg) and ![Web](https://example.com/a.png)\n\n```js\nimport nothing from \"./ignored\"\n```\n";
        assert_eq!(
            references(body),
            vec![
                Reference::Import("./Tuner".to_string()),
                Reference::Import("parameter".to_string()),
                Reference::Image {
                    address: "./string.svg".to_string(),
                    described: true,
                },
            ]
        );
    }

    #[test]
    fn an_order_number_is_not_part_of_the_name() {
        assert_eq!(ordered_name("02-one-step"), (Some(2), "one-step"));
        assert_eq!(ordered_name("10_frame"), (Some(10), "frame"));
        assert_eq!(ordered_name("one-step"), (None, "one-step"));
        assert_eq!(ordered_name("01"), (None, "01"));
        assert_eq!(ordered_name("3-"), (None, "3-"));
        assert_eq!(ordered_name("-x"), (None, "-x"));
    }
}
