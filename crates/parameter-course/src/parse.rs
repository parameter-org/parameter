//! The records in a course's files: a topic file and a question file. The
//! manifest, `parameter.toml`, is [`crate::manifest`].
//!
//! A topic and a question are each one `.mdx` file. The file starts with a
//! TOML header between two `+++` lines, and the rest is the body. The header
//! is everything this library needs. The body is MDX, which the app renders
//! and this library does not parse.

use serde::Deserialize;

use crate::error::{Error, err};

/// The file that makes a directory a topic, and holds its lesson.
pub const TOPIC_FILE: &str = "topic.mdx";
/// The file that makes a folder below a topic a question.
pub const QUESTION_FILE: &str = "question.mdx";

/// What a course file may import besides its own files: the player's module,
/// and React, which the app provides.
pub const APP_MODULES: [&str; 2] = ["parameter", "react"];
/// The module compiled JSX imports. A course never writes this import.
pub const JSX_RUNTIME: &str = "react/jsx-runtime";
/// The course's source folder, for a link that does not depend on where it is
/// written.
pub const COURSE_PREFIX: &str = "@course/";

#[derive(Debug, Clone, PartialEq)]
pub struct Topic {
    /// The topic's name: its path under the source folder, with order numbers
    /// removed.
    pub id: String,
    /// The topic's folder, relative to the course root, as it is on disk.
    pub dir: String,
    /// The topic's place among the course's topics, in path order, from 0.
    pub order: usize,
    pub title: String,
    /// The topics this one builds on. A study tool does not teach this topic
    /// before them.
    pub requires: Vec<String>,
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
    /// The score, from 0 to 1, at which an answer has passed. Full marks
    /// unless the check says otherwise.
    pub pass: f64,
}

/// How a question is graded. [`crate::check`] says what each kind means.
#[derive(Debug, Clone, PartialEq)]
pub enum Check {
    /// A typed answer, compared with each string in `accept`.
    Exact { accept: Vec<String> },
    /// One of `choices`, compared with `answer`.
    Choice { choices: Vec<String>, answer: String },
    /// The learner writes an answer, sees the criterion, and judges how much
    /// of it their answer meets.
    SelfRate { criterion: String },
    /// A component in the prompt reports the score.
    Custom,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct TopicToml {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    requires: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct QuestionToml {
    kind: String,
    #[serde(default)]
    accept: Option<Vec<String>>,
    #[serde(default)]
    choices: Option<Vec<String>>,
    #[serde(default)]
    answer: Option<String>,
    #[serde(default)]
    criterion: Option<String>,
    /// A number: TOML may write it as an integer or a float.
    #[serde(default)]
    pass: Option<toml::Value>,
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
    let title = parsed
        .title
        .map(|title| title.trim().to_string())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| id.to_string());
    Ok(Topic {
        id: id.to_string(),
        dir: String::new(),
        order: 0,
        title,
        requires,
        lesson: body.trim().to_string(),
    })
}

/// A topic file with its `requires` set to `requires`, and everything else as
/// it was written: the rest of the header, its comments, and the lesson. An
/// empty list takes the key out. `None` when the file has no `requires` to
/// change, or its header cannot be read.
pub fn with_requires(text: &str, requires: &[String]) -> Option<String> {
    let (header, _) = split_header(text).ok()?;
    // `header` is a slice of `text`, so where it starts is a difference of
    // addresses, and nothing is searched for.
    let start = header.as_ptr() as usize - text.as_ptr() as usize;
    let mut document: toml_edit::DocumentMut = header.parse().ok()?;
    let old = document.get("requires")?.as_value()?.clone();
    if requires.is_empty() {
        document.remove("requires");
    } else {
        let mut names: toml_edit::Array = requires.iter().map(String::as_str).collect();
        // A comment after the list stays after it.
        *names.decor_mut() = old.decor().clone();
        document["requires"] = toml_edit::value(names);
    }
    let rewritten = document.to_string();
    Some(format!(
        "{}{rewritten}{}",
        &text[..start],
        &text[start + header.len()..]
    ))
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
            "question `{id}` has no header. A question starts with `+++`, a `kind`, and `+++`"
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
    let pass = match &parsed.pass {
        None => Ok(1.0),
        Some(value) => value
            .as_float()
            .or_else(|| value.as_integer().map(|n| n as f64))
            .filter(|pass| *pass > 0.0 && *pass <= 1.0)
            .ok_or_else(|| format!("question `{id}` has a `pass` that is not a number above 0 and at most 1")),
    };
    let (check, mut problems) = read_check(id, parsed);
    let pass = match pass {
        Ok(pass) => pass,
        Err(problem) => {
            problems.push(problem);
            1.0
        }
    };
    let prompt = body.trim().to_string();
    if prompt.is_empty() {
        problems.push(format!("question `{id}` has no prompt below its header"));
    }
    let file = check.map(|check| Question {
        id: id.to_string(),
        file: String::new(),
        prompt,
        check,
        pass,
    });
    QuestionRead { file, problems }
}

fn read_check(id: &str, check: QuestionToml) -> (Option<Check>, Vec<String>) {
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
            vec![format!("question `{id}` needs a kind: exact, choice, self, or custom")],
        ),
    }
}

fn stray_check_fields(id: &str, kind: &str, check: &QuestionToml, allowed: &[&str]) -> Vec<String> {
    let present = [
        ("accept", check.accept.is_some()),
        ("choices", check.choices.is_some()),
        ("answer", check.answer.is_some()),
        ("criterion", check.criterion.is_some()),
    ];
    // `pass` belongs to every kind.
    present
        .into_iter()
        .filter(|(name, set)| *set && !allowed.contains(name))
        .map(|(name, _)| format!("question `{id}` is kind {kind}, which does not use `{name}`"))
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

/// A folder's name without its order number. A leading run of digits and a
/// `-` order the folder and are not part of its name: `02-one-step` is named
/// `one-step`. Any other folder is named as it is written, `10` included.
pub fn folder_name(name: &str) -> &str {
    let digits = name.chars().take_while(char::is_ascii_digit).count();
    match name[digits..].strip_prefix('-') {
        Some(rest) if digits > 0 && !rest.is_empty() => rest,
        _ => name,
    }
}

/// The order of two folder names, the way a file browser sorts them: runs of
/// digits compare as numbers, and everything else as text. `2` comes before
/// `10`, and `9-scales` before `10-chords`. Names that compare equal this
/// way, such as `2-a` and `02-a`, fall back to plain text.
pub fn natural_order(left: &str, right: &str) -> std::cmp::Ordering {
    fn runs(name: &str) -> Vec<(bool, &str)> {
        let mut out = Vec::new();
        let bytes = name.as_bytes();
        let mut start = 0;
        for at in 1..=bytes.len() {
            if at == bytes.len() || bytes[at].is_ascii_digit() != bytes[start].is_ascii_digit() {
                out.push((bytes[start].is_ascii_digit(), &name[start..at]));
                start = at;
            }
        }
        out
    }
    let (a, b) = (runs(left), runs(right));
    for ((a_digits, a_run), (b_digits, b_run)) in a.iter().zip(&b) {
        let order = if *a_digits && *b_digits {
            let (a_trim, b_trim) = (a_run.trim_start_matches('0'), b_run.trim_start_matches('0'));
            a_trim.len().cmp(&b_trim.len()).then_with(|| a_trim.cmp(b_trim))
        } else {
            a_run.cmp(b_run)
        };
        if order.is_ne() {
            return order;
        }
    }
    a.len().cmp(&b.len()).then_with(|| left.cmp(right))
}

/// A topic's or a question's name: parts joined with `/`, each lowercase
/// letters, digits, and `-`.
pub fn valid_id(id: &str) -> bool {
    id.split('/').all(crate::manifest::valid_part)
}

/// Whether a given answer matches an expected one: equal once each is
/// trimmed, lowercased, and has every run of whitespace made one space. An
/// empty answer matches nothing.
pub fn equivalent(given: &str, expected: &str) -> bool {
    let given = normalize_answer(given);
    !given.is_empty() && given == normalize_answer(expected)
}

fn normalize_answer(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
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
            "+++\ntitle = \" One step \"\nrequires = [\"equality\", \"integers\"]\n+++\n\nUndo it.\n",
        )
        .unwrap();
        assert_eq!(parsed.title, "One step");
        assert_eq!(parsed.requires, vec!["equality", "integers"]);
        assert_eq!(parsed.lesson, "Undo it.");

        let bare = load_topic("integers", "Add them.\n").unwrap();
        assert_eq!(bare.title, "integers");
        assert!(bare.requires.is_empty());

        for refused in [
            "practice = [\"equality\"]",
            "aliases = [\"one-step\"]",
            "requires = [\"equality\", \"equality\"]",
            "requires = [\"Equality\"]",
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
        let exact = question("+++\nkind = \"exact\"\naccept = [\"5\", \"x = 5\"]\n+++\nWhat is −3 + 8?\n").unwrap();
        assert_eq!(exact.prompt, "What is −3 + 8?");
        match exact.check {
            Check::Exact { accept } => {
                assert!(equivalent(" 5 ", &accept[0]));
                assert!(equivalent("X  =  5", "x = 5"));
                assert!(!equivalent("5", "x = 5"));
                assert!(!equivalent("x=5", "x = 5"));
                assert!(!equivalent("", ""));
            }
            other => panic!("expected exact, got {other:?}"),
        }

        let choice =
            question("+++\nkind = \"choice\"\nchoices = [\"5\", \"-5\"]\nanswer = \"-5\"\n+++\nWhat is 4 + −9?\n")
                .unwrap();
        assert!(matches!(choice.check, Check::Choice { .. }));

        let rated = question(
            "+++\nkind = \"self\"\ncriterion = \"Both sides are the same number.\"\n+++\nSay what an equation claims.\n",
        )
        .unwrap();
        assert_eq!(
            rated.check,
            Check::SelfRate {
                criterion: "Both sides are the same number.".to_string()
            }
        );

        let custom = question("+++\nkind = \"custom\"\n+++\nimport Ear from \"@course/Ear\"\n\n<Ear />\n").unwrap();
        assert_eq!(custom.check, Check::Custom);

        assert!(
            question(
                "+++\nkind = \"choice\"\nchoices = [\"5\", \"-5\"]\nanswer = \"-5\"\naccept = [\"5\"]\n+++\nWhich?\n"
            )
            .unwrap_err()
            .contains("does not use `accept`")
        );
        assert!(
            question("+++\nkind = \"custom\"\naccept = [\"5\"]\n+++\n<Ear />\n")
                .unwrap_err()
                .contains("does not use `accept`")
        );
        assert!(question("What is 2 + 3?\n").unwrap_err().contains("has no header"));
        assert!(
            question("+++\nkind = \"exact\"\naccept = [\"5\"]\n+++\n\n")
                .unwrap_err()
                .contains("has no prompt")
        );
        assert!(
            question("+++\nkind = \"page\"\n+++\nTap.\n")
                .unwrap_err()
                .contains("exact, choice, self, or custom")
        );
        assert!(question("+++\nprompt = \"Old\"\nkind = \"exact\"\naccept = [\"5\"]\n+++\nNew\n").is_err());
        // The fields are the header's own: there is no `[check]` table.
        assert!(question("+++\n[check]\nkind = \"exact\"\naccept = [\"5\"]\n+++\nQ?\n").is_err());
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
    fn requires_is_rewritten_and_the_rest_is_left_alone() {
        let text = "+++\n# Why it waits.\ntitle = \"Frame\"\nrequires = [\n  \"fifth\",\n  \"octave\",\n]\n+++\n\nThe lesson.\n";
        let moved = with_requires(text, &["fifths/perfect".into(), "octave".into()]).unwrap();
        assert_eq!(
            moved,
            "+++\n# Why it waits.\ntitle = \"Frame\"\nrequires = [\"fifths/perfect\", \"octave\"]\n+++\n\nThe lesson.\n"
        );
        assert_eq!(
            load_topic("frame", &moved).unwrap().requires,
            vec!["fifths/perfect", "octave"]
        );
        let gone = with_requires(text, &[]).unwrap();
        assert_eq!(gone, "+++\n# Why it waits.\ntitle = \"Frame\"\n+++\n\nThe lesson.\n");
        assert_eq!(with_requires("+++\ntitle = \"A\"\n+++\nBody\n", &["b".into()]), None);
    }

    #[test]
    fn requires_written_any_way_toml_allows_is_rewritten() {
        let cases = [
            // Spacing, a comment after it, and one between the items.
            "+++\ntitle = \"F\"\nrequires=[\"a\" ,# why\n \"b\"] # both\n+++\nBody\n",
            // A literal string, and a `]` inside a string.
            "+++\ntitle = \"F\"\nrequires = ['a', \"b]\"]\n+++\nBody\n",
            // Another key after it, on the same line as the closing bracket's line.
            "+++\nrequires = [\"a\"]\ntitle = \"F\"\n+++\nBody\n",
            // Windows line endings.
            "+++\r\ntitle = \"F\"\r\nrequires = [\"a\"]\r\n+++\r\nBody\r\n",
        ];
        for text in cases {
            let moved = with_requires(text, &["c".into()]).unwrap();
            let topic = load_topic("f", &moved).unwrap_or_else(|error| panic!("{moved:?}: {error}"));
            assert_eq!(topic.requires, vec!["c"], "{moved:?}");
            assert!(moved.ends_with("Body\n") || moved.ends_with("Body\r\n"), "{moved:?}");
        }
        let commented = with_requires(cases[0], &["c".into()]).unwrap();
        assert!(commented.contains("# both"), "{commented:?}");
        // A key named like it is not it.
        assert_eq!(
            with_requires("+++\ntitle = \"F\"\nrequires_note = \"x\"\n+++\n", &["c".into()]),
            None
        );
    }

    #[test]
    fn an_order_number_is_not_part_of_the_name() {
        assert_eq!(folder_name("02-one-step"), "one-step");
        assert_eq!(folder_name("10_frame"), "10_frame");
        assert_eq!(folder_name("one-step"), "one-step");
        assert_eq!(folder_name("10"), "10");
        assert_eq!(folder_name("3-"), "3-");
        assert_eq!(folder_name("-x"), "-x");
    }

    #[test]
    fn folders_sort_the_way_a_file_browser_sorts_them() {
        let mut names = vec![
            "10-chords",
            "c",
            "9-scales",
            "2",
            "10",
            "b",
            "02-a",
            "2-a",
            "a1",
            "a10",
            "a2",
        ];
        names.sort_by(|a, b| natural_order(a, b));
        assert_eq!(
            names,
            vec![
                "2",
                "02-a",
                "2-a",
                "9-scales",
                "10",
                "10-chords",
                "a1",
                "a2",
                "a10",
                "b",
                "c"
            ]
        );
    }
}
