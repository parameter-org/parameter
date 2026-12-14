//! `parameter lock`: record what became of every topic that left the course,
//! so a learner's progress follows it, and the course as it is now.
//!
//! It records what is certain on its own: a topic whose questions all moved to
//! one new topic is that topic, renamed. It asks about the rest, or takes the
//! answer from `--moved` and `--removed` when no one is there to ask.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufRead, IsTerminal, Write};
use std::path::Path;

use parameter_course::{Changes, History, LOCK, Moved, Outline, Severity, outline, validate, with_requires};

use crate::report::{Out, shown};
use crate::{Failure, Select, select};

/// What the author said on the command line.
#[derive(Default)]
pub struct Answers {
    /// `OLD=NEW`, or `OLD=NEW,NEW` for a split. Given more than once, the
    /// new names add up.
    pub moved: Vec<String>,
    pub removed: Vec<String>,
}

pub fn run(out: &Out, path: &Path, select: &Select, answers: &Answers) -> Result<bool, Failure> {
    for dir in select::courses(path, select)? {
        lock(out, &dir, answers)?;
    }
    Ok(true)
}

/// Write a new course's lock file, with no history yet.
pub fn start(dir: &Path) -> Result<(), Failure> {
    let found = outline(dir);
    if found.topics.is_empty() {
        return Ok(());
    }
    let mut history = History::default();
    history.record(Vec::new(), found.snapshot());
    write(dir, &history)
}

fn lock(out: &Out, dir: &Path, answers: &Answers) -> Result<(), Failure> {
    let label = shown(dir).display().to_string();
    // Only the folders are needed: a mistake in a file does not stop the
    // history being recorded, and a `requires` that names a moved topic is
    // one of the things this fixes.
    let found = outline(dir);
    let recorded = found.history.clone().map_err(|message| {
        Failure(format!(
            "{label}: {message}. Restore {LOCK} from version control, or delete it and run `parameter lock` to start it again, which forgets the history in it"
        ))
    })?;
    if found.topics.is_empty() {
        return Err(Failure(format!(
            "{label} has no topics, so there is nothing to record. `parameter check` says why"
        )));
    }
    let now = found.snapshot();
    let Some(mut history) = recorded else {
        let mut history = History::default();
        history.record(Vec::new(), now);
        write(dir, &history)?;
        out.status(
            "Locked",
            &format!("{label}: started {LOCK} with {} topics", found.topics.len()),
        );
        return Ok(());
    };
    let changes = history.changes(&now);
    if changes.is_empty() {
        if !answers.moved.is_empty() || !answers.removed.is_empty() {
            return Err(Failure(format!(
                "{label}: no topic has left the course since {LOCK} was written, so there is nothing to say where one went"
            )));
        }
        let before = history.render();
        history.record(Vec::new(), now);
        if history.render() == before {
            out.status("Locked", &format!("{label}: {LOCK} is up to date"));
        } else {
            write(dir, &history)?;
            out.status(
                "Locked",
                &format!("{label}: no topic moved; recorded the questions as they are now"),
            );
        }
        return Ok(());
    }

    let current: BTreeSet<String> = now.keys().cloned().collect();
    let mut decided = told(&label, answers, &changes, &current)?;
    let mut certain = BTreeSet::new();
    let guesses = history.guess(&changes, &now);
    for guess in guesses.iter().filter(|guess| guess.sure) {
        if !decided.contains_key(&guess.from) {
            decided.insert(guess.from.clone(), guess.to.clone());
            certain.insert(guess.from.clone());
        }
    }
    let open: Vec<&String> = changes
        .gone
        .iter()
        .filter(|gone| !decided.contains_key(*gone))
        .collect();
    if !open.is_empty() {
        if std::io::stdin().is_terminal() {
            for gone in open {
                let guess = guesses
                    .iter()
                    .find(|guess| &guess.from == gone)
                    .map(|guess| guess.to.clone());
                let to = ask(gone, guess.as_deref(), &changes, &current)?;
                decided.insert(gone.clone(), to);
            }
        } else {
            let lines: Vec<String> = open
                .iter()
                .map(|gone| {
                    let guess = guesses.iter().find(|guess| &guess.from == *gone);
                    match guess.map(|guess| guess.to.as_slice()) {
                        Some([one]) => format!(
                            "  `{gone}`: some of its questions are in `{one}`. If it became that topic, say `--moved {gone}={one}`. Otherwise `--moved {gone}=<topic>`, or `--removed {gone}`"
                        ),
                        Some(many) => format!(
                            "  `{gone}`: its questions are in {}. If it was split, say `--moved {gone}={}`. Otherwise `--moved {gone}=<topic>`, or `--removed {gone}`",
                            many.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(" and "),
                            many.join(",")
                        ),
                        None => format!(
                            "  `{gone}`: say `--moved {gone}=<topic>`, more than once for a split, or `--removed {gone}`"
                        ),
                    }
                })
                .collect();
            return Err(Failure(format!(
                "{label}: these topics have left the course, and parameter cannot tell what became of them:\n{}",
                lines.join("\n")
            )));
        }
    }

    let reused: Vec<String> = changes.new.iter().filter(|name| history.knows(name)).cloned().collect();
    let moved: Vec<Moved> = changes
        .gone
        .iter()
        .map(|gone| Moved {
            from: gone.clone(),
            to: decided[gone].clone(),
        })
        .collect();
    let summary = describe(&moved, &changes, &certain);
    history.record(moved, now);
    write(dir, &history)?;
    out.status("Locked", &label);
    for line in &summary {
        out.note(line);
    }
    for line in fix_requires(dir, &found, &history)? {
        out.note(&line);
    }
    let errors = validate(dir)
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity == Severity::Error)
        .count();
    if errors > 0 {
        out.note(&format!(
            "the course still has {errors} {}: `parameter check` lists them",
            if errors == 1 { "error" } else { "errors" }
        ));
    }
    for name in reused {
        out.note(&format!(
            "`{name}` was a topic's name before, so learners' old answers to it count for the new `{name}`. If it is a different topic, give it another name"
        ));
    }
    Ok(())
}

/// The answers from `--moved` and `--removed`, checked against the course.
fn told(
    label: &str,
    answers: &Answers,
    changes: &Changes,
    current: &BTreeSet<String>,
) -> Result<BTreeMap<String, Vec<String>>, Failure> {
    let mut decided: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let gone_list = || {
        changes
            .gone
            .iter()
            .map(|name| format!("`{name}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let check_gone = |name: &str| {
        if changes.gone.iter().any(|gone| gone == name) {
            Ok(())
        } else {
            Err(Failure(format!(
                "{label}: `{name}` has not left the course since {LOCK} was written. The topics that have: {}",
                gone_list()
            )))
        }
    };
    for given in &answers.moved {
        let Some((from, to)) = given.split_once('=') else {
            return Err(Failure(format!(
                "`--moved {given}` needs an old name and a new one, as in `--moved frame=intervals/frame`"
            )));
        };
        check_gone(from)?;
        for name in to.split(',').map(str::trim).filter(|name| !name.is_empty()) {
            if !current.contains(name) {
                return Err(Failure(format!(
                    "{label}: `--moved {given}` names `{name}`, which is not a topic of the course"
                )));
            }
            let targets = decided.entry(from.to_string()).or_default();
            if !targets.iter().any(|target| target == name) {
                targets.push(name.to_string());
            }
        }
    }
    for name in &answers.removed {
        check_gone(name)?;
        if decided.get(name).is_some_and(|to| !to.is_empty()) {
            return Err(Failure(format!(
                "{label}: `{name}` is given both `--moved` and `--removed`"
            )));
        }
        decided.insert(name.clone(), Vec::new());
    }
    Ok(decided)
}

/// Ask what became of one topic.
fn ask(
    gone: &str,
    guess: Option<&[String]>,
    changes: &Changes,
    current: &BTreeSet<String>,
) -> Result<Vec<String>, Failure> {
    let mut err = std::io::stderr();
    let _ = writeln!(err, "\n`{gone}` is no longer in the course. What became of it?");
    let mut choices: Vec<(String, Option<Vec<String>>)> = Vec::new();
    if let Some(guess) = guess {
        let text = match guess {
            [one] => format!("It is now `{one}`. Some of its questions are there."),
            many => format!(
                "It was split into {}. Its questions are there.",
                many.iter()
                    .map(|name| format!("`{name}`"))
                    .collect::<Vec<_>>()
                    .join(" and ")
            ),
        };
        choices.push((text, Some(guess.to_vec())));
    }
    choices.push(("It became another topic, or several.".into(), None));
    choices.push((
        "It was removed. Learners lose their progress on it.".into(),
        Some(Vec::new()),
    ));
    for (number, (text, _)) in choices.iter().enumerate() {
        let _ = writeln!(err, "  {}. {text}", number + 1);
    }
    let picked = loop {
        let line = prompt(&format!("Choose 1 to {}: ", choices.len()))?;
        match line.trim().parse::<usize>() {
            Ok(number) if (1..=choices.len()).contains(&number) => break number - 1,
            _ => {}
        }
    };
    if let Some(to) = &choices[picked].1 {
        return Ok(to.clone());
    }
    // New topics first: a moved topic is most likely one of them.
    let mut topics: Vec<&String> = changes.new.iter().collect();
    topics.extend(current.iter().filter(|name| !changes.new.contains(name)));
    for (number, name) in topics.iter().enumerate() {
        let new = if changes.new.contains(name) { "  (new)" } else { "" };
        let _ = writeln!(err, "  {:>2}. {name}{new}", number + 1);
    }
    loop {
        let line = prompt("Which topics did it become? Their numbers, separated by spaces: ")?;
        let numbers: Option<Vec<usize>> = line.split_whitespace().map(|word| word.parse().ok()).collect();
        match numbers {
            Some(numbers) if !numbers.is_empty() && numbers.iter().all(|n| (1..=topics.len()).contains(n)) => {
                let mut to: Vec<String> = Vec::new();
                for number in numbers {
                    let name = topics[number - 1].clone();
                    if !to.contains(&name) {
                        to.push(name);
                    }
                }
                return Ok(to);
            }
            _ => {}
        }
    }
}

fn prompt(text: &str) -> Result<String, Failure> {
    let mut err = std::io::stderr();
    let _ = write!(err, "{text}");
    let _ = err.flush();
    let mut line = String::new();
    let read = std::io::stdin()
        .lock()
        .read_line(&mut line)
        .map_err(|error| Failure(error.to_string()))?;
    if read == 0 {
        return Err(Failure(format!(
            "stopped before every topic was answered; {LOCK} was not changed"
        )));
    }
    Ok(line)
}

/// One line for each thing that happened to the course's topics.
/// `found` holds the topics whose move was recorded without asking.
fn describe(moved: &[Moved], changes: &Changes, found: &BTreeSet<String>) -> Vec<String> {
    let mut lines = Vec::new();
    let mut into: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for record in moved {
        for to in &record.to {
            into.entry(to.as_str()).or_default().push(record.from.as_str());
        }
    }
    let quoted = |names: &[String]| {
        names
            .iter()
            .map(|name| format!("`{name}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    for record in moved {
        let line = match record.to.as_slice() {
            [] => format!("removed `{}`: learners lose their progress on it", record.from),
            [one] if into[one.as_str()].len() > 1 => format!("merged `{}` into `{one}`", record.from),
            [one] if found.contains(&record.from) => {
                format!("renamed `{}` to `{one}`: its questions moved with it", record.from)
            }
            [one] => format!("renamed `{}` to `{one}`", record.from),
            many => format!("split `{}` into {}", record.from, quoted(many)),
        };
        lines.push(line);
    }
    for name in &changes.new {
        if !into.contains_key(name.as_str()) {
            lines.push(format!("new `{name}`"));
        }
    }
    lines
}

fn write(dir: &Path, history: &History) -> Result<(), Failure> {
    replace(&dir.join(LOCK), &history.render())
}

/// Write a file whole: beside it first, then put in its place, so a command
/// stopped partway leaves the old file and never half of the new one. The
/// file keeps its permissions.
fn replace(path: &Path, text: &str) -> Result<(), Failure> {
    let fail = |error: std::io::Error| Failure(format!("{}: {error}", path.display()));
    let mut file = atomic_write_file::AtomicWriteFile::open(path).map_err(fail)?;
    file.write_all(text.as_bytes()).map_err(fail)?;
    file.commit().map_err(fail)
}

/// Point every `requires` that names a topic which moved at what it became:
/// the new name for a rename, every part for a split, and nothing for a
/// removal. A name the history does not know is left for `check` to report.
fn fix_requires(dir: &Path, found: &Outline, history: &History) -> Result<Vec<String>, Failure> {
    let current: BTreeSet<String> = found.topics.keys().cloned().collect();
    let mut lines = Vec::new();
    for (name, topic) in &found.topics {
        let Some(before) = &topic.requires else {
            continue;
        };
        let mut after: Vec<String> = Vec::new();
        let mut said = Vec::new();
        for required in before {
            let leads = if current.contains(required) {
                vec![required.clone()]
            } else if history.knows(required) {
                let leads = history.resolve(required, &current);
                said.push(match leads.as_slice() {
                    [] => format!("dropped `{required}`, which was removed"),
                    many => format!(
                        "`{required}` is now {}",
                        many.iter()
                            .map(|lead| format!("`{lead}`"))
                            .collect::<Vec<_>>()
                            .join(" and ")
                    ),
                });
                leads
            } else {
                vec![required.clone()]
            };
            for lead in leads {
                if &lead != name && !after.contains(&lead) {
                    after.push(lead);
                }
            }
        }
        if &after == before {
            continue;
        }
        let path = dir.join(&topic.dir).join("topic.mdx");
        let text = fs::read_to_string(&path).map_err(|error| Failure(format!("{}: {error}", path.display())))?;
        if let Some(changed) = with_requires(&text, &after) {
            replace(&path, &changed)?;
            lines.push(format!("updated `requires` in `{name}`: {}", said.join(", ")));
        }
    }
    Ok(lines)
}
