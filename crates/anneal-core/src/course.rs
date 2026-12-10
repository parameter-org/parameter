use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::build;
use crate::error::{Error, err};
use crate::parse::{Check, QuestionFile, TOPIC_FILE, TopicFile, equivalent};
use crate::scheduler::{self, Attempt, Graph, Kind, PASSES, PracticeSpec, Rating, Replay, TopicSpec};
use crate::validate::{self, CourseBody, Diagnostic, Severity};

/// Where a topic stands for the learner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Status {
    Locked,
    New,
    Learning,
    Due,
    Retained,
}

/// What the app shows beside the session: each topic and where it stands.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CourseSnapshot {
    pub title: String,
    /// In teach order: by depth, then by title.
    pub topics: Vec<TopicCard>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TopicCard {
    /// The topic's name.
    pub id: String,
    pub title: String,
    pub status: Status,
    /// Days until this topic is due. Zero when it is due now. Null until it
    /// is learned.
    pub due_in_days: Option<f32>,
    pub successes: u32,
    pub attempts: u32,
}

/// The next thing to show: a question, and the lesson that goes with it.
/// The page loads both by their course paths.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Step {
    pub kind: Kind,
    /// The lesson comes first: the topic is new to the learner.
    pub show_lesson: bool,
    pub has_lesson: bool,
    pub topic: String,
    pub title: String,
    /// The course path of the topic file, which holds the lesson.
    pub lesson_path: String,
    pub question_id: String,
    /// The course path of the question file.
    pub prompt_path: String,
    pub check: CheckView,
    pub refreshes: Vec<String>,
    pub successes: u32,
    pub attempts: u32,
    /// Counted successes a topic needs before it is learned.
    pub passes: u32,
}

/// What the app needs to draw the answer. The answer key stays here.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export)]
pub enum CheckView {
    Exact,
    Choice {
        choices: Vec<String>,
    },
    #[serde(rename = "self")]
    SelfRate,
    /// A component in the prompt reports the rating.
    Custom,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Reply {
    pub question_id: String,
    pub revealed: bool,
    pub text: Option<String>,
    pub choice: Option<String>,
    /// The rating, when the person or a component gave one. The app works
    /// out the rating of an `exact` or `choice` answer itself.
    pub rating: Option<Rating>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Outcome {
    pub logged: bool,
    pub rating: Option<Rating>,
    pub correct: Option<bool>,
    /// The accepted answer or the criterion, as plain text.
    pub criterion: Option<String>,
}

/// An open course: its files read, its graph built, and its log replayed
/// from. A course is opened once and then asked for one step after another.
/// Nothing is read from the course folder again until it is opened again.
pub struct Course {
    root: PathBuf,
    title: String,
    retention: f32,
    topics: BTreeMap<String, TopicFile>,
    /// Question name to its file.
    questions: BTreeMap<String, QuestionFile>,
    /// A name a topic used to have, to the name it has now.
    renamed: BTreeMap<String, String>,
    question_order: BTreeMap<String, Vec<String>>,
    graph: Graph,
    /// Where attempts are appended.
    log_path: PathBuf,
    /// The log, joined to the questions of this course. It is read once,
    /// when the course is opened, and each new attempt is added to it.
    log: Vec<Attempt>,
    /// The log, replayed. Each new attempt is added to it, so a step or an
    /// answer does not replay the log again.
    replay: Replay,
}

impl Course {
    /// The folder this course was opened from.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Open a course, when the one pass over the folder reports no error.
    /// `log_path` is the attempt log to replay and append to. `retention` is
    /// the learner's target, from 0.5 through 0.99.
    pub fn open(root: &Path, log_path: &Path, retention: f32) -> Result<Self, Error> {
        let (course, diagnostics) = Self::open_with_report(root, log_path, retention)?;
        course.ok_or_else(|| {
            let first = diagnostics
                .into_iter()
                .find(|diagnostic| diagnostic.severity == Severity::Error);
            err(first.map_or_else(|| "the course did not open".to_string(), |first| first.message))
        })
    }

    /// Open a course, and return everything the one pass over the folder
    /// found. The course is `None` when the pass reports an error. The folder
    /// is read once for both.
    pub fn open_with_report(
        root: &Path,
        log_path: &Path,
        retention: f32,
    ) -> Result<(Option<Self>, Vec<Diagnostic>), Error> {
        scheduler::check_target(retention)?;
        let (files, diagnostics) = validate::read(root);
        if diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error)
        {
            return Ok((None, diagnostics));
        }
        let mut renamed = BTreeMap::new();
        for (name, topic) in &files.topics {
            for alias in &topic.aliases {
                renamed.insert(alias.clone(), name.clone());
            }
        }
        let graph = build_graph(&files.topics, &files.question_order)?;
        let mut course = Self {
            retention,
            root: root.to_path_buf(),
            title: files.course.map(|course| course.title).unwrap_or_default(),
            topics: files.topics,
            questions: files.questions,
            renamed,
            question_order: files.question_order,
            log_path: log_path.to_path_buf(),
            log: Vec::new(),
            replay: Replay::new(&graph, &[])?,
            graph,
        };
        course.log = course.read_log()?;
        course.replay = Replay::new(&course.graph, &course.log)?;
        Ok((Some(course), diagnostics))
    }

    /// Every MDX file of the course that has to be compiled: each lesson,
    /// prompt, and snippet, as the whole file.
    pub fn mdx_sources(&self) -> Result<Vec<CourseBody>, Error> {
        let lessons = self
            .topics
            .values()
            .filter(|topic| !topic.lesson.is_empty())
            .map(|topic| format!("{}/{TOPIC_FILE}", topic.dir));
        let prompts = self.questions.values().map(|question| question.file.clone());
        build::sources(&self.root, lessons.chain(prompts).collect())
    }

    /// The log, with each line joined to a question in the current course.
    ///
    /// The logged string is the question's name: its topic's name, then its
    /// path under the topic. A question that is still there is itself. A topic that was renamed is found through its aliases. A
    /// question that is gone still names its topic, so the line credits that
    /// topic through the topic's first question. A line whose topic is gone
    /// stays in the file and takes no part in replay.
    fn read_log(&self) -> Result<Vec<Attempt>, Error> {
        let mut attempts = read_log(&self.log_path)?;
        attempts.retain_mut(|attempt| match self.resolve_logged(&attempt.question) {
            Some(question) => {
                attempt.question = question;
                true
            }
            None => false,
        });
        Ok(attempts)
    }

    fn resolve_logged(&self, logged: &str) -> Option<String> {
        if self.questions.contains_key(logged) {
            return Some(logged.to_string());
        }
        // The longest start of the path that names a topic, now or once.
        let (topic, rest) = logged.rmatch_indices('/').find_map(|(at, _)| {
            let name = &logged[..at];
            let topic = self.renamed.get(name).map(String::as_str).unwrap_or(name);
            self.question_order
                .contains_key(topic)
                .then_some((topic, &logged[at + 1..]))
        })?;
        let moved = format!("{topic}/{rest}");
        if self.questions.contains_key(&moved) {
            return Some(moved);
        }
        self.question_order.get(topic)?.first().cloned()
    }

    pub fn snapshot(&self, now: u64) -> Result<CourseSnapshot, Error> {
        let progress = self.replay.progress(&self.graph, now, self.retention)?;
        let mut cards = Vec::new();
        for (id, topic) in &self.topics {
            let view = &progress.topics[id];
            let locked = topic.requires.iter().any(|required| !progress.topics[required].learned);
            cards.push((
                view.depth,
                TopicCard {
                    id: id.clone(),
                    title: topic.title.clone(),
                    status: status_of(view.learned, view.due, view.attempts, locked),
                    due_in_days: view.due_in_days,
                    successes: view.successes,
                    attempts: view.attempts,
                },
            ));
        }
        cards.sort_by(|left, right| left.0.cmp(&right.0).then(left.1.title.cmp(&right.1.title)));
        Ok(CourseSnapshot {
            title: self.title.clone(),
            topics: cards.into_iter().map(|(_, card)| card).collect(),
        })
    }

    pub fn current_step(&self, now: u64) -> Result<Option<Step>, Error> {
        let Some(chosen) = self.replay.next_question(&self.graph, now, self.retention)? else {
            return Ok(None);
        };
        let topic_id = &chosen.task.topic;
        let view = self
            .replay
            .topic(&self.graph, topic_id, now, self.retention)?
            .ok_or_else(|| err(format!("missing topic `{topic_id}`")))?;
        let question = self
            .questions
            .get(&chosen.task.question)
            .ok_or_else(|| err(format!("missing question `{}`", chosen.task.question)))?;
        let topic = &self.topics[topic_id];
        Ok(Some(Step {
            kind: chosen.task.kind,
            show_lesson: chosen.task.kind == Kind::Teach && view.attempts == 0,
            has_lesson: !topic.lesson.is_empty(),
            topic: topic_id.clone(),
            title: topic.title.clone(),
            lesson_path: format!("{}/{TOPIC_FILE}", topic.dir),
            question_id: question.id.clone(),
            prompt_path: question.file.clone(),
            check: check_view(question),
            refreshes: chosen.refreshes,
            successes: view.successes,
            attempts: view.attempts,
            passes: PASSES,
        }))
    }

    pub fn submit_attempt(&mut self, reply: &Reply, now: u64) -> Result<Outcome, Error> {
        let chosen = self
            .replay
            .next_question(&self.graph, now, self.retention)?
            .ok_or_else(|| err("nothing is due and nothing is ready to learn"))?;
        if reply.question_id != chosen.task.question {
            return Err(err("that is not the current question"));
        }
        let question = self
            .questions
            .get(&reply.question_id)
            .ok_or_else(|| err(format!("missing question `{}`", reply.question_id)))?;
        if reply.revealed {
            return Ok(outcome_of(false, None, None, criterion_of(question)));
        }
        let graded = grade(question, reply)?;
        let Some(rating) = graded.rating else {
            return Ok(outcome_of(false, None, None, graded.criterion));
        };
        let attempt = Attempt {
            at: now,
            question: reply.question_id.clone(),
            rating,
        };
        append_log(&self.log_path, &attempt)?;
        // An attempt dated before the latest one, after the clock was set
        // back, has its place earlier in the replay.
        if self.replay.push(&self.graph, &attempt).is_err() {
            self.log.push(attempt);
            self.replay = Replay::new(&self.graph, &self.log)?;
        } else {
            self.log.push(attempt);
        }
        Ok(outcome_of(true, Some(rating), graded.correct, graded.criterion))
    }
}

fn build_graph(
    topics: &BTreeMap<String, TopicFile>,
    question_order: &BTreeMap<String, Vec<String>>,
) -> Result<Graph, Error> {
    let mut specs = Vec::new();
    let mut practice = Vec::new();
    for (id, topic) in topics {
        let questions = question_order.get(id).cloned().unwrap_or_default();
        if questions.is_empty() {
            return Err(err(format!("topic `{id}` has no questions")));
        }
        specs.push(TopicSpec {
            id: id.clone(),
            requires: topic.requires.clone(),
            questions,
            order: topic.order.clone(),
        });
        for earlier in &topic.practice {
            practice.push(PracticeSpec {
                topic: id.clone(),
                earlier: earlier.clone(),
            });
        }
    }
    Graph::new(specs, practice)
}

/// A reply, graded.
struct Graded {
    /// `None` while the person still has to rate their own answer.
    rating: Option<Rating>,
    /// Whether it was right, when the app can tell.
    correct: Option<bool>,
    /// What to show beside the reply.
    criterion: Option<String>,
}

fn grade(question: &QuestionFile, reply: &Reply) -> Result<Graded, Error> {
    // The app can tell right from wrong and nothing finer, so a right answer
    // is Good and a wrong one is Again.
    let marked = |correct: bool, shown: String| Graded {
        rating: Some(if correct { Rating::Good } else { Rating::Again }),
        correct: Some(correct),
        criterion: Some(shown),
    };
    let written = |value: &Option<String>| {
        value
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_string)
    };
    match &question.check {
        Check::Exact { accept } => {
            let text = written(&reply.text).ok_or_else(|| err("write an answer first"))?;
            let correct = accept.iter().any(|expected| equivalent(&text, expected));
            Ok(marked(correct, accept.join("\n")))
        }
        Check::Choice { choices: _, answer } => {
            let choice = written(&reply.choice).ok_or_else(|| err("choose an answer first"))?;
            Ok(marked(equivalent(&choice, answer), answer.clone()))
        }
        Check::SelfRate { criterion } => {
            if reply.rating.is_none() && written(&reply.text).is_none() {
                return Err(err("write an answer first"));
            }
            Ok(Graded {
                rating: reply.rating,
                correct: None,
                criterion: Some(criterion.clone()),
            })
        }
        Check::Custom => {
            let rating = reply
                .rating
                .ok_or_else(|| err("the question did not report a rating"))?;
            Ok(Graded {
                rating: Some(rating),
                correct: None,
                criterion: None,
            })
        }
    }
}

fn criterion_of(question: &QuestionFile) -> Option<String> {
    match &question.check {
        Check::Exact { accept } => Some(accept.join("\n")),
        Check::Choice { answer, .. } => Some(answer.clone()),
        Check::SelfRate { criterion } => Some(criterion.clone()),
        Check::Custom => None,
    }
}

fn outcome_of(logged: bool, rating: Option<Rating>, correct: Option<bool>, criterion: Option<String>) -> Outcome {
    Outcome {
        logged,
        rating,
        correct,
        criterion,
    }
}

fn check_view(question: &QuestionFile) -> CheckView {
    match &question.check {
        Check::Exact { .. } => CheckView::Exact,
        Check::Choice { choices, .. } => CheckView::Choice {
            choices: choices.clone(),
        },
        Check::SelfRate { .. } => CheckView::SelfRate,
        Check::Custom => CheckView::Custom,
    }
}

fn status_of(learned: bool, due: bool, attempts: u32, locked: bool) -> Status {
    if learned && due {
        Status::Due
    } else if learned {
        Status::Retained
    } else if locked && attempts == 0 {
        Status::Locked
    } else if attempts == 0 {
        Status::New
    } else {
        Status::Learning
    }
}

fn read_log(path: &Path) -> Result<Vec<Attempt>, Error> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(path).map_err(|error| err(error.to_string()))?;
    let complete = text.ends_with('\n') || text.is_empty();
    let mut lines = text.lines().collect::<Vec<_>>();
    if !complete {
        lines.pop();
    }
    let mut attempts = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let attempt = serde_json::from_str::<Attempt>(line)
            .map_err(|error| err(format!("attempt log line {} is not an attempt: {error}", index + 1)))?;
        attempts.push(attempt);
    }
    Ok(attempts)
}

fn append_log(path: &Path, attempt: &Attempt) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| err(error.to_string()))?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| err(error.to_string()))?;
    let encoded = serde_json::to_string(attempt).map_err(|error| err(error.to_string()))?;
    writeln!(file, "{encoded}").map_err(|error| err(error.to_string()))?;
    file.sync_all().map_err(|error| err(error.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The log of a course a test wrote is inside it. An example course is
    /// only read, so its log is a file that does not exist.
    fn log_of(root: &Path) -> PathBuf {
        if root.starts_with(std::env::temp_dir()) {
            root.join(".anneal/attempts.jsonl")
        } else {
            std::env::temp_dir().join("anneal-no-log/attempts.jsonl")
        }
    }

    fn open(root: &Path) -> Result<Course, Error> {
        Course::open(root, &log_of(root), 0.9)
    }

    fn snapshot(root: &Path, now: u64) -> Result<CourseSnapshot, Error> {
        open(root)?.snapshot(now)
    }

    fn current_step(root: &Path, now: u64) -> Result<Option<Step>, Error> {
        open(root)?.current_step(now)
    }

    fn submit_attempt(root: &Path, reply: &Reply, now: u64) -> Result<Outcome, Error> {
        open(root)?.submit_attempt(reply, now)
    }

    /// A private log in an example course can be from a real sitting.
    /// Replay rejects an attempt dated after `now`.
    fn wall_now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .unwrap_or(0)
    }

    fn topic(root: &Path, name: &str, header: &str, lesson: &str) {
        let dir = root.join("topics").join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(TOPIC_FILE), format!("+++\n{header}+++\n\n{lesson}\n")).unwrap();
    }

    fn question(root: &Path, path: &str, check: &str, prompt: &str) {
        let file = root.join(format!("topics/{path}/question.mdx"));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, format!("+++\n[check]\n{check}+++\n\n{prompt}\n")).unwrap();
    }

    fn write_course(root: &Path) {
        let _ = fs::remove_dir_all(root);
        fs::create_dir_all(root.join("components")).unwrap();
        fs::write(root.join("course.toml"), "format = 3\ntitle = \"Sums\"\n").unwrap();
        fs::write(
            root.join("components/Tap.tsx"),
            "import { useAttempt } from \"anneal\"\nexport default function Tap() {\n  const { submit } = useAttempt()\n  return <button onClick={() => submit(1)}>yes</button>\n}\n",
        )
        .unwrap();
        topic(root, "early", "", "Add small numbers.");
        topic(
            root,
            "late",
            "requires = [\"early\"]\npractice = [\"early\"]\n",
            "Use the sum inside a larger problem.",
        );
        question(
            root,
            "early/01-sum",
            "kind = \"exact\"\naccept = [\"5\"]\n",
            "What is 2 + 3?",
        );
        question(
            root,
            "early/02-sign",
            "kind = \"choice\"\nchoices = [\"5\", \"-5\"]\nanswer = \"-5\"\n",
            "What is 4 + −9?",
        );
        question(
            root,
            "late/01-use",
            "kind = \"self\"\ncriterion = \"The same operation is done to both sides.\"\n",
            "Explain the step.",
        );
        question(
            root,
            "late/02-tap",
            "kind = \"custom\"\n",
            "import Tap from \"@course/components/Tap\"\n\n<Tap />",
        );
    }

    #[test]
    fn the_host_follows_the_next_question_and_a_reveal_writes_nothing() {
        let root = std::env::temp_dir().join(format!("anneal-app-{}", std::process::id()));
        write_course(&root);
        let step = current_step(&root, 1_000).unwrap().unwrap();
        assert_eq!(step.topic, "early");
        assert_eq!(step.kind, Kind::Teach);
        assert!(step.show_lesson);
        let revealed = submit_attempt(
            &root,
            &Reply {
                question_id: step.question_id.clone(),
                revealed: true,
                text: None,
                choice: None,
                rating: None,
            },
            1_001,
        )
        .unwrap();
        assert!(!revealed.logged);
        assert!(
            !snapshot(&root, 1_002)
                .unwrap()
                .topics
                .iter()
                .any(|card| card.attempts > 0 && card.id == "early")
                || snapshot(&root, 1_002)
                    .unwrap()
                    .topics
                    .iter()
                    .find(|card| card.id == "early")
                    .unwrap()
                    .attempts
                    == 0
        );

        let wrong = submit_attempt(
            &root,
            &Reply {
                question_id: "late/use".into(),
                revealed: false,
                text: Some("no".into()),
                choice: None,
                rating: Some(Rating::Easy),
            },
            1_003,
        );
        assert!(wrong.is_err());

        let step = current_step(&root, 1_004).unwrap().unwrap();
        assert!(matches!(step.check, CheckView::Exact));
        let graded = submit_attempt(
            &root,
            &Reply {
                question_id: step.question_id,
                revealed: false,
                text: Some("5".into()),
                choice: None,
                rating: Some(Rating::Again),
            },
            1_005,
        )
        .unwrap();
        assert!(graded.logged);
        assert_eq!(graded.rating, Some(Rating::Good));
        let early = snapshot(&root, 1_006)
            .unwrap()
            .topics
            .into_iter()
            .find(|card| card.id == "early")
            .unwrap();
        assert_eq!(early.successes, 1);
        assert!(!matches!(early.status, Status::Due | Status::Retained));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn three_successes_write_a_memory_and_then_the_next_topic_is_taught() {
        let root = std::env::temp_dir().join(format!("anneal-master-{}", std::process::id()));
        write_course(&root);
        let mut now = 10_u64;
        for _ in 0..3 {
            let step = current_step(&root, now).unwrap().unwrap();
            assert_eq!(step.topic, "early");
            let (text, choice) = match &step.check {
                CheckView::Exact => (Some("5".to_string()), None),
                CheckView::Choice { .. } => (None, Some("-5".to_string())),
                other => panic!("early only has exact and choice, got {other:?}"),
            };
            let graded = submit_attempt(
                &root,
                &Reply {
                    question_id: step.question_id,
                    revealed: false,
                    text,
                    choice,
                    rating: Some(Rating::Again),
                },
                now,
            )
            .unwrap();
            assert_eq!(graded.rating, Some(Rating::Good));
            now += 1;
        }
        let step = current_step(&root, now).unwrap().unwrap();
        assert_eq!(step.topic, "late");
        assert_eq!(step.kind, Kind::Teach);
        let self_pending = submit_attempt(
            &root,
            &Reply {
                question_id: step.question_id.clone(),
                revealed: false,
                text: Some("both sides".into()),
                choice: None,
                rating: None,
            },
            now + 1,
        )
        .unwrap();
        assert!(!self_pending.logged);
        assert!(self_pending.criterion.unwrap().contains("both sides"));
        let still = current_step(&root, now + 2).unwrap().unwrap();
        assert_eq!(still.question_id, step.question_id);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_equations_course_loads_its_graph() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/equations");
        let now = wall_now();
        let snap = snapshot(&root, now).unwrap();
        assert_eq!(snap.topics.len(), 6);
        let course = open(&root).unwrap();
        assert_eq!(course.topics["solving/one-step"].practice, vec!["foundations/equality"]);
        assert_eq!(course.topics["solving/both-sides"].practice, vec!["solving/two-step"]);
        assert!(
            course.topics["solving/two-step"]
                .practice
                .iter()
                .all(|earlier| earlier != "solving/like-terms")
        );
        // The folder is `02-solving/01-one-step`. The numbers order it and are not in its name.
        assert_eq!(course.topics["solving/one-step"].dir, "topics/02-solving/01-one-step");
        assert!(matches!(
            course.questions["foundations/equality/keep-it-level"].check,
            Check::Custom
        ));
        assert!(!course.topics.contains_key("solving/inequalities"));
        assert_eq!(course.topics["solving/one-step"].title, "One-step equations");
        let step = current_step(&root, now).unwrap().unwrap();
        assert_eq!(step.topic, "foundations/integers");
        assert_eq!(step.kind, Kind::Teach);
        assert!(step.show_lesson);
        assert!(matches!(step.check, CheckView::Exact));
    }

    #[test]
    fn the_intervals_course_loads_its_graph() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/intervals");
        let now = wall_now();
        let snap = snapshot(&root, now).unwrap();
        assert_eq!(snap.topics.len(), 4);
        let course = open(&root).unwrap();
        assert!(course.question_order.values().all(|questions| questions.len() == 3));
        assert_eq!(course.topics["frame"].practice, vec!["fifth", "octave"]);
        assert!(course.topics["fifth"].practice.is_empty());
        assert!(matches!(
            course.questions["higher/hear-the-higher"].check,
            Check::Custom
        ));
        assert!(matches!(course.questions["fifth/hear-the-fifth"].check, Check::Custom));
        let step = current_step(&root, now).unwrap().unwrap();
        assert_eq!(step.topic, "higher");
        assert_eq!(step.kind, Kind::Teach);
        assert!(step.show_lesson);
        assert!(step.has_lesson);
        assert_eq!(step.lesson_path, "topics/01-higher/topic.mdx");
        assert_eq!(step.prompt_path, "topics/01-higher/01-which-is-higher/question.mdx");
        assert!(matches!(step.check, CheckView::Exact));
        let octave = snap.topics.iter().find(|card| card.id == "octave").unwrap();
        assert_eq!(octave.status, Status::Locked);
    }

    #[test]
    fn a_partial_last_line_is_not_an_attempt() {
        let root = std::env::temp_dir().join(format!("anneal-partial-{}", std::process::id()));
        write_course(&root);
        let path = root.join(".anneal/attempts.jsonl");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            "{\"at\":1,\"question\":\"early/01-sum\",\"rating\":3}\n{\"at\":2,\"question\":\"early/01-sum\",\"rating\":3}",
        )
        .unwrap();
        let early = snapshot(&root, 10)
            .unwrap()
            .topics
            .into_iter()
            .find(|card| card.id == "early")
            .unwrap();
        assert_eq!(early.successes, 1);
        assert_eq!(early.attempts, 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_renamed_topic_keeps_its_attempts_through_an_alias() {
        let root = std::env::temp_dir().join(format!("anneal-move-{}", std::process::id()));
        write_course(&root);
        let path = root.join(".anneal/attempts.jsonl");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            "{\"at\":1,\"question\":\"early/01-sum\",\"rating\":3}\n{\"at\":2,\"question\":\"gone/01\",\"rating\":3}\n",
        )
        .unwrap();
        fs::rename(root.join("topics/early"), root.join("topics/sums")).unwrap();
        topic(&root, "sums", "aliases = [\"early\"]\n", "Add small numbers.");
        topic(
            &root,
            "late",
            "requires = [\"sums\"]\npractice = [\"sums\"]\n",
            "Later.",
        );
        let snap = snapshot(&root, 10).unwrap();
        let sums = snap.topics.iter().find(|card| card.id == "sums").unwrap();
        // The line under the old name counts. The line for a topic that is
        // not in the course is left out and does not stop the load.
        assert_eq!(sums.attempts, 1);
        assert_eq!(sums.successes, 1);
        topic(&root, "late", "aliases = [\"early\"]\n", "Later.");
        assert!(snapshot(&root, 10).unwrap_err().message.contains("is on both"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_question_in_a_group_is_joined_by_its_whole_path() {
        let root = std::env::temp_dir().join(format!("anneal-deep-{}", std::process::id()));
        write_course(&root);
        question(
            &root,
            "early/harder/carry",
            "kind = \"exact\"\naccept = [\"12\"]\n",
            "What is 7 + 5?",
        );
        fs::rename(root.join("topics/early"), root.join("topics/sums")).unwrap();
        topic(&root, "sums", "aliases = [\"early\"]\n", "Add small numbers.");
        topic(&root, "late", "requires = [\"sums\"]\n", "Later.");
        let course = open(&root).unwrap();
        // Under the name it has now, under the topic's old name, and when the
        // question itself is gone: the topic is the longest start that names one.
        assert_eq!(
            course.resolve_logged("sums/harder/carry").as_deref(),
            Some("sums/harder/carry")
        );
        assert_eq!(
            course.resolve_logged("early/harder/carry").as_deref(),
            Some("sums/harder/carry")
        );
        assert_eq!(
            course.resolve_logged("early/harder/gone"),
            course.question_order["sums"].first().cloned()
        );
        assert_eq!(course.resolve_logged("nowhere/harder/carry"), None);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_deleted_question_keeps_credit_on_its_topic() {
        let root = std::env::temp_dir().join(format!("anneal-drop-{}", std::process::id()));
        write_course(&root);
        let path = root.join(".anneal/attempts.jsonl");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{\"at\":1,\"question\":\"early/02-sign\",\"rating\":3}\n").unwrap();
        fs::remove_dir_all(root.join("topics/early/02-sign")).unwrap();
        let early = snapshot(&root, 10)
            .unwrap()
            .topics
            .into_iter()
            .find(|card| card.id == "early")
            .unwrap();
        assert_eq!(early.attempts, 1);
        let _ = fs::remove_dir_all(&root);
    }
}
