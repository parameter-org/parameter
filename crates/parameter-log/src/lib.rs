//! The log: what a learner has done, in every course: each answer they gave
//! and each lesson they read. It is kept by the learner and shared by every
//! player on their devices. It names what was shown, and never copies it.
//!
//! The log is a folder of JSONL files. Each writer, one player running on
//! one device, adds to a file of its own that it named when it started, so
//! no two writers ever share a file and nothing is locked, as Maildir keeps
//! mail. A sync tool that copies the folder between devices only ever copies
//! whole files. A reader reads every file and merges them, as `journalctl`
//! merges journal files: each line is a fact with an id of its own, so
//! merging is keeping every line once.
//!
//! [`Home`] finds the folder. [`Writer`] adds answers and lessons. [`Log`]
//! reads and merges, and reads only what is new when it is refreshed.
//! [`join`] and [`join_lessons`] join a course's lines to the course as it is
//! now, following its `parameter.lock` when topics have moved.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use parameter_course::{Course, Error};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

fn err(message: impl Into<String>) -> Error {
    Error::new(message)
}

/// How hard an answer felt, when the player asked the learner. A question
/// never says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    Hard,
    Easy,
}

/// One answer: which question of which course, when, and the result. Its
/// line in the log has `"kind": "answer"`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Answer {
    /// Unique to this line. A writer gives each a UUIDv7; a reader takes any
    /// string, and keeps one line for each id.
    pub id: String,
    /// When it was answered: Unix time in whole seconds.
    pub at: u64,
    /// The course, by its source, which is what identifies a course.
    pub course: String,
    /// The version of the course it was answered in, when the player knows
    /// it: a tag or a commit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The question's file as it was shown, by [`hash`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    /// The question's name when it was answered.
    pub question: String,
    /// From 0 to 1.
    pub score: f64,
    /// Whether the score reached the question's pass mark when it was
    /// answered.
    pub passed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response: Option<String>,
    /// Seconds from the question being shown to its answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<Effort>,
    /// The player that wrote it, by a short name of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player: Option<String>,
}

/// A lesson that was shown: which topic of which course, when, and for how
/// long. Its line in the log has `"kind": "lesson"`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lesson {
    /// Unique to this line, as an answer's is.
    pub id: String,
    /// When it was shown: Unix time in whole seconds.
    pub at: u64,
    /// The course, by its source.
    pub course: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The topic's file as it was shown, by [`hash`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    /// The topic's name when it was shown.
    pub topic: String,
    /// Seconds the lesson was on screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player: Option<String>,
}

/// A line that takes back an earlier line, such as an answer given by
/// mistake. The line stays in its file; every reader leaves it out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Retraction {
    id: String,
    at: u64,
    retracts: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    player: Option<String>,
}

/// A line of the log, as it is written: its `kind`, then its fields.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Line<'a> {
    Answer(&'a Answer),
    Lesson(&'a Lesson),
    Retraction(&'a Retraction),
}

/// What names a file as it was shown, in the log: the first 16 hexadecimal
/// digits of the SHA-256 of its bytes. With the course's version it says
/// exactly what the learner saw, even of a course that is not in Git.
pub fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .take(8)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn check_common(id: &str, course: &str, duration: Option<f64>) -> Result<(), String> {
    if id.is_empty() {
        return Err("`id` is empty".into());
    }
    if course.is_empty() {
        return Err("`course` is empty".into());
    }
    if duration.is_some_and(|seconds| seconds.is_nan() || seconds < 0.0) {
        return Err("`duration` is negative".into());
    }
    Ok(())
}

impl Lesson {
    fn check(&self) -> Result<(), String> {
        check_common(&self.id, &self.course, self.duration)?;
        if self.topic.is_empty() {
            return Err("`topic` is empty".into());
        }
        Ok(())
    }
}

impl Answer {
    fn check(&self) -> Result<(), String> {
        check_common(&self.id, &self.course, self.duration)?;
        if !(0.0..=1.0).contains(&self.score) {
            return Err(format!("`score` is {}, and a score is from 0 to 1", self.score));
        }
        Ok(())
    }
}

/// Where a person's Parameter files are on this device, each where the
/// platform keeps that kind of file:
///
/// | | macOS | Linux | Windows |
/// | --- | --- | --- | --- |
/// | the log | `~/Library/Application Support/Parameter/log` | `~/.local/share/parameter/log` | `%LOCALAPPDATA%\Parameter\log` |
/// | `config.toml` | `~/Library/Application Support/Parameter` | `~/.config/parameter` | `%APPDATA%\Parameter` |
/// | the device id | `~/Library/Application Support/Parameter` | `~/.local/state/parameter` | `%LOCALAPPDATA%\Parameter` |
///
/// On Linux each honours its XDG variable. The log and the device id are
/// local on Windows, so they do not roam between machines with a profile;
/// the config roams. `PARAMETER_HOME` puts all three in one folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Home {
    /// The log is in `log/` here.
    data: PathBuf,
    config: PathBuf,
    /// The device id is here.
    state: PathBuf,
}

/// The config file in [`Home`]. Its `log` key moves the log elsewhere, such
/// as into a folder a sync tool keeps.
pub const CONFIG: &str = "config.toml";

#[derive(Deserialize, Default)]
struct Config {
    log: Option<String>,
}

impl Home {
    /// `PARAMETER_HOME` when it is set, and otherwise the platform's places,
    /// as [`dirs`] gives them.
    pub fn find() -> Result<Self, Error> {
        if let Some(dir) = std::env::var_os("PARAMETER_HOME").filter(|dir| !dir.is_empty()) {
            return Ok(Self::at(dir));
        }
        // Linux names a folder in lowercase; macOS and Windows capitalise it.
        let name = if cfg!(any(target_os = "macos", windows)) {
            "Parameter"
        } else {
            "parameter"
        };
        let missing = || err("there is no home folder to keep the log in. Set PARAMETER_HOME");
        let data = dirs::data_local_dir().ok_or_else(missing)?.join(name);
        let config = dirs::config_dir().ok_or_else(missing)?.join(name);
        // Only Linux has a place for state; elsewhere it is local data.
        let state = dirs::state_dir().map_or_else(|| data.clone(), |dir| dir.join(name));
        Ok(Self { data, config, state })
    }

    /// A home with everything in `dir`, as a test or a self-check uses.
    pub fn at(dir: impl Into<PathBuf>) -> Self {
        let dir = dir.into();
        Self {
            data: dir.clone(),
            config: dir.clone(),
            state: dir,
        }
    }

    /// The config file: it may say where the log is.
    pub fn config_file(&self) -> PathBuf {
        self.config.join(CONFIG)
    }

    /// The log's folder: `PARAMETER_LOG` when it is set, then the config
    /// file's `log`, and otherwise `log/` in this home's data. A leading `~/`
    /// in the config file is the user's home folder.
    pub fn log_dir(&self) -> Result<PathBuf, Error> {
        if let Some(dir) = std::env::var_os("PARAMETER_LOG").filter(|dir| !dir.is_empty()) {
            return Ok(PathBuf::from(dir));
        }
        let path = self.config_file();
        if path.is_file() {
            let text = fs::read_to_string(&path).map_err(|error| err(format!("{}: {error}", path.display())))?;
            let config: Config =
                toml::from_str(&text).map_err(|error| err(format!("{}: {}", path.display(), error.message())))?;
            if let Some(log) = config.log {
                return Ok(match (log.strip_prefix("~/"), dirs::home_dir()) {
                    (Some(rest), Some(home)) => home.join(rest),
                    _ => PathBuf::from(log),
                });
            }
        }
        Ok(self.data.join("log"))
    }

    /// This device's id: a random UUID, made the first time it is asked for,
    /// and kept apart from the log, which may be synced, so each device keeps
    /// its own. A file that does not hold one is given a new one.
    pub fn device(&self) -> Result<String, Error> {
        let path = self.state.join("device");
        if let Ok(text) = fs::read_to_string(&path) {
            let id = text.trim();
            if is_uuid(id) {
                return Ok(id.to_string());
            }
        }
        let id = uuid::Uuid::new_v4().to_string();
        fs::create_dir_all(&self.state).map_err(|error| err(format!("{}: {error}", self.state.display())))?;
        fs::write(&path, format!("{id}\n")).map_err(|error| err(format!("{}: {error}", path.display())))?;
        Ok(id)
    }
}

/// A UUID as the log writes one: lowercase, with hyphens.
fn is_uuid(id: &str) -> bool {
    uuid::Uuid::try_parse(id).is_ok_and(|parsed| parsed.hyphenated().to_string() == id)
}

/// Adds answers to the log, in a file of its own.
///
/// A writer is one session of one player. Its file is named
/// `<device>-<file>.jsonl`, where `<file>` is a UUIDv7 made when the file is
/// started, so no other writer ever adds to it. It starts a file when it
/// starts, and another when the UTC month changes, so a file started in a
/// past month never changes again. Nothing is locked.
#[derive(Debug)]
pub struct Writer {
    dir: PathBuf,
    device: String,
    player: String,
    file: Mutex<Current>,
}

/// The file a writer is adding to.
#[derive(Debug)]
struct Current {
    /// The UTC month it is for.
    month: (i64, u32),
    path: PathBuf,
    /// Open once the first line is written.
    file: Option<File>,
}

impl Writer {
    /// A writer for `player`, a short name such as `para`, on `device`, a
    /// UUID such as [`Home::device`] gives.
    pub fn new(dir: impl Into<PathBuf>, device: &str, player: &str) -> Result<Self, Error> {
        if !is_uuid(device) {
            return Err(err(format!("`{device}` is not a device id: a UUID, in lowercase")));
        }
        let dir = dir.into();
        let file = Mutex::new(Current {
            month: year_month(now()),
            path: file_path(&dir, device),
            file: None,
        });
        Ok(Self {
            dir,
            device: device.to_string(),
            player: player.to_string(),
            file,
        })
    }

    /// Add an answer. Its `id` and `player` are filled in here when they are
    /// empty. Returns the answer as it was written.
    pub fn answer(&self, mut answer: Answer) -> Result<Answer, Error> {
        if answer.id.is_empty() {
            answer.id = new_id();
        }
        if answer.player.is_none() {
            answer.player = Some(self.player.clone());
        }
        answer.check().map_err(err)?;
        self.append(&Line::Answer(&answer))?;
        Ok(answer)
    }

    /// Add a lesson that was shown, as [`Writer::answer`] adds an answer.
    pub fn lesson(&self, mut lesson: Lesson) -> Result<Lesson, Error> {
        if lesson.id.is_empty() {
            lesson.id = new_id();
        }
        if lesson.player.is_none() {
            lesson.player = Some(self.player.clone());
        }
        lesson.check().map_err(err)?;
        self.append(&Line::Lesson(&lesson))?;
        Ok(lesson)
    }

    /// Take back the line with id `line`.
    pub fn retract(&self, line: &str, at: u64) -> Result<(), Error> {
        let retraction = Retraction {
            id: new_id(),
            at,
            retracts: line.to_string(),
            player: Some(self.player.clone()),
        };
        self.append(&Line::Retraction(&retraction))
    }

    /// The file this writer is adding to.
    pub fn path(&self) -> PathBuf {
        self.current().path.clone()
    }

    fn current(&self) -> std::sync::MutexGuard<'_, Current> {
        self.file.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Add one line, whole, and wait until it is on disk.
    fn append(&self, line: &Line<'_>) -> Result<(), Error> {
        let line = serde_json::to_string(line).map_err(|error| err(error.to_string()))?;
        let month = year_month(now());
        let mut current = self.current();
        if current.month != month {
            *current = Current {
                month,
                path: file_path(&self.dir, &self.device),
                file: None,
            };
        }
        let path = current.path.clone();
        let fail = |error: std::io::Error| err(format!("{}: {error}", path.display()));
        if current.file.is_none() {
            fs::create_dir_all(&self.dir).map_err(|error| err(format!("{}: {error}", self.dir.display())))?;
            let file = OpenOptions::new().append(true).create(true).open(&path).map_err(fail)?;
            current.file = Some(file);
        }
        let Some(file) = current.file.as_mut() else {
            return Err(err("the log file is not open"));
        };
        let mut text = String::with_capacity(line.len() + 1);
        text.push_str(&line);
        text.push('\n');
        file.write_all(text.as_bytes())
            .and_then(|()| file.sync_data())
            .map_err(fail)
    }
}

/// A new file's path: the device, and a UUIDv7 that says when it was started.
fn file_path(dir: &Path, device: &str) -> PathBuf {
    dir.join(format!("{device}-{}.jsonl", uuid::Uuid::now_v7()))
}

/// A new answer's id: a UUIDv7, which sorts by time.
pub fn new_id() -> String {
    uuid::Uuid::now_v7().to_string()
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The UTC year and month of a Unix time.
fn year_month(secs: u64) -> (i64, u32) {
    // Howard Hinnant's days-to-civil.
    let days = (secs / 86_400) as i64 + 719_468;
    let era = days.div_euclid(146_097);
    let day = days.rem_euclid(146_097);
    let year_of_era = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
    let day_of_year = day - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let mp = (5 * day_of_year + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month)
}

/// A line of the log that was not read, and why. It stays in its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub file: String,
    pub line: usize,
    pub message: String,
}

/// The log, read and merged. Refreshing it reads only what was added since.
#[derive(Debug, Default)]
pub struct Log {
    dir: PathBuf,
    /// For each file, how far it has been read, and how many lines.
    read: BTreeMap<String, (u64, usize)>,
    answers: BTreeMap<String, Answer>,
    lessons: BTreeMap<String, Lesson>,
    retracted: BTreeSet<String>,
    problems: Vec<Problem>,
}

impl Log {
    /// Read the log in `dir`. A folder that is not there is an empty log.
    pub fn open(dir: impl Into<PathBuf>) -> Result<Self, Error> {
        let mut log = Self {
            dir: dir.into(),
            ..Self::default()
        };
        log.refresh()?;
        Ok(log)
    }

    /// Read what was added since the log was last read, by this player or
    /// any other. Returns whether a line came or went. A file that got
    /// shorter, or went away, was rewritten, so the whole log is read again.
    pub fn refresh(&mut self) -> Result<bool, Error> {
        let mut files: Vec<(String, PathBuf)> = match fs::read_dir(&self.dir) {
            Ok(entries) => entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "jsonl"))
                .filter_map(|path| Some((path.file_name()?.to_str()?.to_string(), path)))
                .collect(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(err(format!("{}: {error}", self.dir.display()))),
        };
        files.sort();
        let names: BTreeSet<&String> = files.iter().map(|(name, _)| name).collect();
        let rewritten = self.read.keys().any(|name| !names.contains(name))
            || files.iter().any(|(name, path)| {
                let length = fs::metadata(path).map_or(0, |meta| meta.len());
                self.read.get(name).is_some_and(|(offset, _)| length < *offset)
            });
        let before = (self.answers.len(), self.lessons.len(), self.retracted.len());
        if rewritten {
            self.read.clear();
            self.answers.clear();
            self.lessons.clear();
            self.retracted.clear();
            self.problems.clear();
        }
        for (name, path) in files {
            self.read_file(&name, &path)?;
        }
        Ok(rewritten || before != (self.answers.len(), self.lessons.len(), self.retracted.len()))
    }

    fn read_file(&mut self, name: &str, path: &Path) -> Result<(), Error> {
        let fail = |error: std::io::Error| err(format!("{}: {error}", path.display()));
        let (offset, mut line_number) = self.read.get(name).copied().unwrap_or((0, 0));
        let mut file = File::open(path).map_err(fail)?;
        file.seek(SeekFrom::Start(offset)).map_err(fail)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(fail)?;
        // Only whole lines. A last line with no newline is still being
        // written, or was cut short by a crash; it is read once it is ended,
        // and a file a crash cut short is never added to again.
        let Some(end) = bytes.iter().rposition(|b| *b == b'\n') else {
            self.read.insert(name.to_string(), (offset, line_number));
            return Ok(());
        };
        let text = String::from_utf8_lossy(&bytes[..=end]);
        for line in text.lines() {
            line_number += 1;
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            match read_line(line) {
                // Merging: the same line in two files, from a sync tool's
                // copy, counts once.
                Ok(Parsed::Answer(answer)) => {
                    self.answers.entry(answer.id.clone()).or_insert(answer);
                }
                Ok(Parsed::Lesson(lesson)) => {
                    self.lessons.entry(lesson.id.clone()).or_insert(lesson);
                }
                Ok(Parsed::Retraction(retraction)) => {
                    self.retracted.insert(retraction.retracts);
                }
                Ok(Parsed::Later) => {}
                Err(message) => self.problems.push(Problem {
                    file: name.to_string(),
                    line: line_number,
                    message,
                }),
            }
        }
        self.read
            .insert(name.to_string(), (offset + end as u64 + 1, line_number));
        Ok(())
    }

    /// Every answer, once, leaving out the ones taken back, by time and then
    /// by id.
    pub fn answers(&self) -> Vec<&Answer> {
        let mut answers: Vec<&Answer> = self
            .answers
            .values()
            .filter(|answer| !self.retracted.contains(&answer.id))
            .collect();
        answers.sort_by(|left, right| left.at.cmp(&right.at).then_with(|| left.id.cmp(&right.id)));
        answers
    }

    /// The answers to one course, identified by its source.
    pub fn answers_to(&self, source: &str) -> Vec<Answer> {
        self.answers()
            .into_iter()
            .filter(|answer| answer.course == source)
            .cloned()
            .collect()
    }

    /// Every lesson shown, once, leaving out the ones taken back, by time and
    /// then by id.
    pub fn lessons(&self) -> Vec<&Lesson> {
        let mut lessons: Vec<&Lesson> = self
            .lessons
            .values()
            .filter(|lesson| !self.retracted.contains(&lesson.id))
            .collect();
        lessons.sort_by(|left, right| left.at.cmp(&right.at).then_with(|| left.id.cmp(&right.id)));
        lessons
    }

    /// The lessons of one course that were shown.
    pub fn lessons_of(&self, source: &str) -> Vec<Lesson> {
        self.lessons()
            .into_iter()
            .filter(|lesson| lesson.course == source)
            .cloned()
            .collect()
    }

    /// Add an answer this player has just written, so that refreshing does
    /// not count it as news.
    pub fn insert(&mut self, answer: Answer) {
        self.answers.entry(answer.id.clone()).or_insert(answer);
    }

    /// Add a lesson this player has just written, as [`Log::insert`] does.
    pub fn insert_lesson(&mut self, lesson: Lesson) {
        self.lessons.entry(lesson.id.clone()).or_insert(lesson);
    }

    /// The lines that were not read.
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

enum Parsed {
    Answer(Answer),
    Lesson(Lesson),
    Retraction(Retraction),
    /// A kind from a later version.
    Later,
}

/// A line as one of the kinds this reader knows, or why it is not one. A
/// field a reader does not know is left alone, and so is a kind, so that a
/// later version can add either.
fn read_line(line: &str) -> Result<Parsed, String> {
    let mut value: serde_json::Value = serde_json::from_str(line).map_err(|_| "it is not JSON".to_string())?;
    let kind = match value.as_object_mut().and_then(|object| object.remove("kind")) {
        Some(serde_json::Value::String(kind)) => kind,
        Some(_) => return Err("`kind` is not a string".into()),
        None => return Err("it has no `kind`".into()),
    };
    match kind.as_str() {
        "answer" => {
            let answer: Answer =
                serde_json::from_value(value).map_err(|error| format!("it is not an answer: {error}"))?;
            answer.check()?;
            Ok(Parsed::Answer(answer))
        }
        "lesson" => {
            let lesson: Lesson =
                serde_json::from_value(value).map_err(|error| format!("it is not a lesson: {error}"))?;
            lesson.check()?;
            Ok(Parsed::Lesson(lesson))
        }
        "retraction" => {
            let retraction: Retraction =
                serde_json::from_value(value).map_err(|error| format!("it is not a retraction: {error}"))?;
            Ok(Parsed::Retraction(retraction))
        }
        _ => Ok(Parsed::Later),
    }
}

/// A course's answers, each joined to the questions it is about in the course
/// as it is now. An answer can join several questions, when its topic was
/// split, and none, when its topic is gone; it stays in the log either way.
pub fn join(course: &Course, answers: Vec<Answer>) -> Vec<Answer> {
    let mut joined = Vec::new();
    for answer in answers {
        for question in resolve(course, &answer.question) {
            joined.push(Answer {
                question,
                ..answer.clone()
            });
        }
    }
    joined
}

/// A course's lessons, each joined to the topics it is about in the course as
/// it is now: itself, when the topic is still there, or the topics the
/// course's history follows it to. A lesson of a topic that is gone joins
/// none.
pub fn join_lessons(course: &Course, lessons: Vec<Lesson>) -> Vec<Lesson> {
    let current: BTreeSet<String> = course.topics.keys().cloned().collect();
    let mut joined = Vec::new();
    for lesson in lessons {
        let topics = if current.contains(&lesson.topic) {
            vec![lesson.topic.clone()]
        } else {
            course.history.resolve(&lesson.topic, &current)
        };
        for topic in topics {
            joined.push(Lesson {
                topic,
                ..lesson.clone()
            });
        }
    }
    joined
}

/// The questions of the course now that a logged question's name stands for.
///
/// A question that is still there is itself. Otherwise the line's topic is
/// the longest start of the name that is a topic, now or in the course's
/// history; it is followed to the topics it stands for now, and the line
/// joins the question with the same name under each, or that topic's first
/// question when there is none.
pub fn resolve(course: &Course, logged: &str) -> Vec<String> {
    if course.questions.contains_key(logged) {
        return vec![logged.to_string()];
    }
    let Some((topic, rest)) = logged.rmatch_indices('/').find_map(|(at, _)| {
        let topic = &logged[..at];
        (course.question_order.contains_key(topic) || course.history.knows(topic)).then_some((topic, &logged[at + 1..]))
    }) else {
        return Vec::new();
    };
    let current: BTreeSet<String> = course.topics.keys().cloned().collect();
    course
        .history
        .resolve(topic, &current)
        .into_iter()
        .filter_map(|topic| {
            let moved = format!("{topic}/{rest}");
            if course.questions.contains_key(&moved) {
                Some(moved)
            } else {
                course.question_order.get(&topic)?.first().cloned()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAPTOP: &str = "0b6f6a42-8c1e-4d2a-9f3b-5e7d1c2a4b60";
    const PHONE: &str = "3c9e2f71-5a4b-4e8d-a1c6-7b2d9e0f8a13";

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("parameter-log-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn answer(question: &str, at: u64) -> Answer {
        Answer {
            id: String::new(),
            at,
            course: "example.com/sums".into(),
            version: None,
            hash: None,
            question: question.into(),
            score: 1.0,
            passed: true,
            response: None,
            duration: Some(2.5),
            effort: None,
            player: None,
        }
    }

    #[test]
    fn an_answer_reads_back_as_it_was_written() {
        let dir = scratch("roundtrip");
        let writer = Writer::new(&dir, LAPTOP, "test").unwrap();
        let written = writer.answer(answer("a/q", 1)).unwrap();
        assert_eq!(written.id.len(), 36);
        assert_eq!(written.player.as_deref(), Some("test"));
        assert_eq!(Log::open(&dir).unwrap().answers(), vec![&written]);
        // `<device>-<file>.jsonl`, where the file's id is a UUIDv7.
        let name = writer.path().file_name().unwrap().to_str().unwrap().to_string();
        let file = name
            .strip_prefix(&format!("{LAPTOP}-"))
            .unwrap()
            .strip_suffix(".jsonl")
            .unwrap();
        assert_eq!(uuid::Uuid::try_parse(file).unwrap().get_version_num(), 7);
        assert!(Writer::new(&dir, "laptop1", "test").is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_new_month_starts_a_new_file() {
        let dir = scratch("month");
        let writer = Writer::new(&dir, LAPTOP, "test").unwrap();
        writer.answer(answer("a/q", 1)).unwrap();
        let first = writer.path();
        // As if the first file was started last month.
        writer.current().month = (2000, 1);
        writer.answer(answer("a/q", 2)).unwrap();
        assert_ne!(writer.path(), first);
        assert_eq!(fs::read_to_string(&first).unwrap().lines().count(), 1);
        assert_eq!(Log::open(&dir).unwrap().answers().len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn two_sessions_on_one_device_never_share_a_file() {
        let dir = scratch("sessions");
        let one = Writer::new(&dir, LAPTOP, "para").unwrap();
        let two = Writer::new(&dir, LAPTOP, "para").unwrap();
        assert_ne!(one.path(), two.path());
        one.answer(answer("a/q", 1)).unwrap();
        two.answer(answer("a/q", 2)).unwrap();
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        assert_eq!(Log::open(&dir).unwrap().answers().len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn devices_merge_and_a_copy_counts_once() {
        let dir = scratch("merge");
        let laptop = Writer::new(&dir, LAPTOP, "test").unwrap();
        let phone = Writer::new(&dir, PHONE, "test").unwrap();
        let first = laptop.answer(answer("a/q", 10)).unwrap();
        let second = phone.answer(answer("a/q", 5)).unwrap();
        // A sync tool's conflicted copy of the laptop's file.
        fs::copy(laptop.path(), dir.join("laptop1 (conflicted copy).jsonl")).unwrap();
        let log = Log::open(&dir).unwrap();
        assert_eq!(log.answers(), vec![&second, &first]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_retraction_takes_an_answer_back_wherever_it_is() {
        let dir = scratch("retract");
        let laptop = Writer::new(&dir, LAPTOP, "test").unwrap();
        let phone = Writer::new(&dir, PHONE, "test").unwrap();
        let wrong = laptop.answer(answer("a/q", 10)).unwrap();
        phone.retract(&wrong.id, 11).unwrap();
        assert!(Log::open(&dir).unwrap().answers().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn refreshing_reads_only_what_another_player_added() {
        let dir = scratch("refresh");
        let one = Writer::new(&dir, LAPTOP, "one").unwrap();
        let two = Writer::new(&dir, LAPTOP, "two").unwrap();
        let mut log = Log::open(&dir).unwrap();
        let mine = one.answer(answer("a/q", 1)).unwrap();
        log.insert(mine.clone());
        assert!(!log.refresh().unwrap(), "its own answer is not news");
        let theirs = two.answer(answer("a/r", 2)).unwrap();
        assert!(log.refresh().unwrap());
        assert_eq!(log.answers(), vec![&mine, &theirs]);
        assert!(!log.refresh().unwrap());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_line_cut_short_is_left_until_it_is_ended() {
        let dir = scratch("torn");
        let writer = Writer::new(&dir, LAPTOP, "test").unwrap();
        let first = writer.answer(answer("a/q", 1)).unwrap();
        let mut file = OpenOptions::new().append(true).open(writer.path()).unwrap();
        file.write_all(br#"{"id":"cut","at":2,"cou"#).unwrap();
        let log = Log::open(&dir).unwrap();
        assert_eq!(log.answers(), vec![&first]);
        assert!(log.problems().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn many_writers_at_once_lose_no_line() {
        let dir = scratch("many");
        let threads: Vec<_> = (0..8)
            .map(|n| {
                let dir = dir.clone();
                std::thread::spawn(move || {
                    let writer = Writer::new(&dir, LAPTOP, &format!("p{n}")).unwrap();
                    for at in 0..50 {
                        writer.answer(answer("a/q", at)).unwrap();
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
        let log = Log::open(&dir).unwrap();
        assert_eq!(log.answers().len(), 400);
        assert!(log.problems().is_empty(), "{:?}", log.problems());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_bad_line_is_skipped_and_reported_and_an_unknown_field_is_not_bad() {
        let dir = scratch("bad");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("x1234-2026-01-abcd.jsonl"),
            [
                r#"{"kind":"answer","id":"a","at":1,"course":"c","question":"a/q","score":1.5,"passed":true}"#,
                r#"{"kind":"answer","id":"b","at":1,"course":"c","question":"a/q","score":1,"passed":true,"effort":"medium"}"#,
                r#"{"kind":"answer","id":"c","at":1,"question":"a/q","score":1,"passed":true}"#,
                "not json",
                r#"{"kind":"answer","id":"d","at":1,"course":"c","question":"a/q","score":1,"passed":true,"later":"field"}"#,
                "",
            ]
            .join("\n"),
        )
        .unwrap();
        let log = Log::open(&dir).unwrap();
        assert_eq!(log.answers().len(), 1);
        assert_eq!(
            log.problems().iter().map(|p| p.line).collect::<Vec<_>>(),
            vec![1, 2, 3, 4]
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_lesson_is_logged_joined_and_taken_back_like_an_answer() {
        let dir = scratch("lesson");
        let writer = Writer::new(&dir, LAPTOP, "test").unwrap();
        let shown = writer
            .lesson(Lesson {
                id: String::new(),
                at: 5,
                course: "example.com/sums".into(),
                version: Some("v0.1.0".into()),
                hash: Some(hash(b"+++\ntitle = \"Sums\"\n+++\n")),
                topic: "sums".into(),
                duration: Some(42.0),
                player: None,
            })
            .unwrap();
        let line = fs::read_to_string(writer.path()).unwrap();
        assert!(line.starts_with(r#"{"kind":"lesson","id":""#), "{line}");
        let log = Log::open(&dir).unwrap();
        assert_eq!(log.lessons_of("example.com/sums"), vec![shown.clone()]);
        assert!(log.answers().is_empty());
        writer.retract(&shown.id, 6).unwrap();
        assert!(Log::open(&dir).unwrap().lessons().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_kind_from_a_later_version_is_passed_over_and_a_line_with_no_kind_is_not() {
        let dir = scratch("kinds");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("x1234-2026-01-abcd.jsonl"),
            concat!(
                r#"{"kind":"bookmark","id":"a","at":1,"course":"c","topic":"t"}"#,
                "\n",
                r#"{"id":"b","at":1,"course":"c","question":"a/q","score":1,"passed":true}"#,
                "\n",
            ),
        )
        .unwrap();
        let log = Log::open(&dir).unwrap();
        assert!(log.answers().is_empty());
        assert_eq!(log.problems().len(), 1, "{:?}", log.problems());
        assert_eq!(log.problems()[0].line, 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_hash_is_the_start_of_the_sha256() {
        assert_eq!(hash(b""), "e3b0c44298fc1c14");
        assert_eq!(hash(b"abc"), "ba7816bf8f01cfea");
    }

    #[test]
    fn the_month_is_utc() {
        assert_eq!(year_month(0), (1970, 1));
        assert_eq!(year_month(1_765_400_000), (2025, 12));
        assert_eq!(year_month(1_709_251_199), (2024, 2));
        assert_eq!(year_month(1_709_251_200), (2024, 3));
    }

    #[test]
    fn home_finds_the_log_and_keeps_a_device_id() {
        let dir = scratch("home");
        let home = Home::at(&dir);
        if std::env::var_os("PARAMETER_LOG").is_none() {
            assert_eq!(home.log_dir().unwrap(), dir.join("log"));
            fs::create_dir_all(&dir).unwrap();
            fs::write(home.config_file(), "log = \"/elsewhere/log\"\n").unwrap();
            assert_eq!(home.log_dir().unwrap(), PathBuf::from("/elsewhere/log"));
        }
        let device = home.device().unwrap();
        assert!(is_uuid(&device));
        assert_eq!(home.device().unwrap(), device);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_platform_places_are_where_the_platform_keeps_them() {
        if std::env::var_os("PARAMETER_HOME").is_some() {
            return;
        }
        let home = Home::find().unwrap();
        let shown = |path: &Path| path.to_string_lossy().replace('\\', "/");
        if cfg!(target_os = "macos") {
            assert!(shown(&home.data).ends_with("Library/Application Support/Parameter"));
            assert_eq!(home.config, home.data);
        } else if cfg!(windows) {
            assert!(shown(&home.data).contains("AppData/Local/Parameter"));
            assert!(shown(&home.config).contains("AppData/Roaming/Parameter"));
            assert_eq!(home.state, home.data);
        } else {
            assert!(shown(&home.data).ends_with("parameter"));
            assert_ne!(home.config, home.data);
        }
    }
}
