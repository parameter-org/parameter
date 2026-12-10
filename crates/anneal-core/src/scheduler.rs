//! Deterministic choice of the next question.
//!
//! Authored records are the topic, the question ids that evidence it, the
//! prerequisite set, and the practice edges. The only learner record is an
//! attempt. Memory is replayed from that log and is never stored.
//! `next_question` is a pure function of the graph, the log, the clock, and the
//! retention target.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::error::{Error, err};

/// Counted successes a topic needs before its memory is written. A miss
/// takes the most recent one back.
pub const PASSES: u32 = 3;
/// Gap from mastery until the first review is due, at a recall of 0.9.
pub const FIRST_GAP_DAYS: f32 = 1.0;
/// Recall used only to size [`FIRST_GAP_DAYS`]. The person's target is separate.
const FIRST_GAP_RECALL: f32 = 0.9;
/// Scales a successful review. Early reviews, where recall is still high, grow less.
const GROWTH: f32 = 8.0;
/// Scales a failed review. Overdue failures, where recall is low, shrink more.
const LAPSE: f32 = 0.45;
const MIN_STRENGTH_DAYS: f32 = 0.25;
const DAY_SECONDS: f32 = 86_400.0;

/// One memory atom. Questions are equivalent probes of this claim.
#[derive(Debug, Clone, PartialEq)]
pub struct TopicSpec {
    pub id: String,
    pub requires: Vec<String>,
    pub questions: Vec<String>,
    /// The order the author gave, outermost first. Empty when none was
    /// given. It only decides between topics that are otherwise equal.
    pub order: Vec<u32>,
}

/// Practicing `topic` counts as `fraction` of `earlier`.
#[derive(Debug, Clone, PartialEq)]
pub struct PracticeSpec {
    pub topic: String,
    pub earlier: String,
    pub fraction: f32,
}

/// One real attempt. `score` is in `[-1, 1]` and is never 0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attempt {
    pub at: u64,
    pub question: String,
    pub score: f32,
}

/// Durability and the review clock. An explicit attempt sets `last` to its
/// time. A practice credit moves `last` toward that time by the credit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Memory {
    pub strength: f32,
    pub last: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TopicView {
    pub id: String,
    pub successes: u32,
    pub attempts: u32,
    pub mastered: bool,
    pub memory: Option<Memory>,
    pub recall: Option<f32>,
    pub due: bool,
    pub depth: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Progress {
    pub topics: BTreeMap<String, TopicView>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A topic that does not yet have a memory.
    Teach,
    /// A retrieval of a mastered topic.
    Review,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub topic: String,
    pub question: String,
    pub kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Next {
    pub task: Task,
    /// Mastered topics whose recall this task would lift above the target
    /// on a full success. Empty while a started topic is still unfinished.
    pub refreshes: Vec<String>,
    /// True when a topic that has already been started is continued.
    pub continuing: bool,
}

#[derive(Debug, Clone)]
struct Topic {
    id: String,
    requires: BTreeSet<String>,
    questions: Vec<String>,
    depth: u32,
    order: Vec<u32>,
}

#[derive(Debug, Clone)]
struct TopicMem {
    /// Questions whose success currently counts, oldest first.
    passed: Vec<String>,
    attempts: u32,
    memory: Option<Memory>,
    reviews: u32,
}

/// The authored course: topics, question ids, prerequisites, practice.
#[derive(Debug, Clone)]
pub struct Graph {
    topics: BTreeMap<String, Topic>,
    /// Question id to topic id.
    questions: BTreeMap<String, String>,
    /// `topic -> (earlier, fraction)` for direct edges.
    down: BTreeMap<String, Vec<(String, f32)>>,
    /// `earlier -> topic` for direct edges, used only to walk penalties.
    up: BTreeMap<String, Vec<(String, f32)>>,
}

impl Graph {
    pub fn new(topics: Vec<TopicSpec>, practice: Vec<PracticeSpec>) -> Result<Self, Error> {
        if topics.is_empty() {
            return Err(err("graph has no topics"));
        }
        let mut by_id: BTreeMap<String, Topic> = BTreeMap::new();
        let mut questions: BTreeMap<String, String> = BTreeMap::new();
        let mut requires: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

        for spec in topics {
            if spec.id.is_empty() {
                return Err(err(format!("bad topic id '{}'", spec.id)));
            }
            if by_id.contains_key(&spec.id) {
                return Err(err(format!("duplicate topic '{}'", spec.id)));
            }
            if spec.questions.is_empty() {
                return Err(err(format!("topic '{}' has no questions", spec.id)));
            }
            for question in &spec.questions {
                if question.is_empty() {
                    return Err(err("empty question id"));
                }
                if questions.contains_key(question) {
                    return Err(err(format!("duplicate question '{question}'")));
                }
                questions.insert(question.clone(), spec.id.clone());
            }
            requires.insert(spec.id.clone(), spec.requires.into_iter().collect());
            by_id.insert(
                spec.id.clone(),
                Topic {
                    id: spec.id,
                    requires: BTreeSet::new(),
                    questions: spec.questions,
                    depth: 0,
                    order: spec.order,
                },
            );
        }

        for (id, reqs) in &requires {
            for req in reqs {
                if req == id {
                    return Err(err(format!("topic '{id}' requires itself")));
                }
                if !by_id.contains_key(req) {
                    return Err(err(format!("topic '{id}' requires unknown '{req}'")));
                }
            }
            by_id.get_mut(id).expect("id was just inserted").requires = reqs.clone();
        }
        ensure_acyclic(
            by_id.keys().cloned(),
            |id| {
                by_id
                    .get(id)
                    .map(|c| c.requires.iter().cloned())
                    .into_iter()
                    .flatten()
            },
            "prerequisite",
        )?;

        let mut depth = BTreeMap::new();
        for id in by_id.keys() {
            depth_of(id, &by_id, &mut depth, &mut BTreeSet::new());
        }
        for (id, topic) in &mut by_id {
            topic.depth = depth[id];
        }

        let mut down: BTreeMap<String, Vec<(String, f32)>> = BTreeMap::new();
        let mut up: BTreeMap<String, Vec<(String, f32)>> = BTreeMap::new();
        let mut seen_practice: BTreeSet<(String, String)> = BTreeSet::new();
        for edge in practice {
            if !by_id.contains_key(&edge.topic) {
                return Err(err(format!(
                    "practice topic '{}' is unknown",
                    edge.topic
                )));
            }
            if !by_id.contains_key(&edge.earlier) {
                return Err(err(format!(
                    "earlier topic '{}' is unknown",
                    edge.earlier
                )));
            }
            if edge.topic == edge.earlier {
                return Err(err(format!(
                    "topic '{}' cannot practice itself",
                    edge.topic
                )));
            }
            if !edge.fraction.is_finite() || edge.fraction <= 0.0 || edge.fraction > 1.0 {
                return Err(err(format!(
                    "practice fraction for '{}' -> '{}' must be in (0, 1]",
                    edge.topic, edge.earlier
                )));
            }
            if !seen_practice.insert((edge.topic.clone(), edge.earlier.clone())) {
                return Err(err(format!(
                    "duplicate practice edge '{}' -> '{}'",
                    edge.topic, edge.earlier
                )));
            }
            down.entry(edge.topic.clone())
                .or_default()
                .push((edge.earlier.clone(), edge.fraction));
            up.entry(edge.earlier.clone())
                .or_default()
                .push((edge.topic.clone(), edge.fraction));
        }
        ensure_acyclic(
            by_id.keys().cloned(),
            |id| {
                down.get(id)
                    .map(|edges| edges.iter().map(|(earlier, _)| earlier.clone()))
                    .into_iter()
                    .flatten()
            },
            "practice",
        )?;

        Ok(Graph {
            topics: by_id,
            questions,
            down,
            up,
        })
    }
}

/// Replay the log. `target` decides `due` and does not change `strength`.
pub fn progress(
    graph: &Graph,
    attempts: &[Attempt],
    now: u64,
    target: f32,
) -> Result<Progress, Error> {
    check_target(target)?;
    let memory = replay(graph, attempts, now)?;
    let mut topics = BTreeMap::new();
    for (id, topic) in &graph.topics {
        let mem = &memory[id];
        let recall = mem.memory.map(|memory| recall_at(memory, now));
        let mastered = mem.memory.is_some();
        let due = recall.is_some_and(|value| value <= target);
        topics.insert(
            id.clone(),
            TopicView {
                id: id.clone(),
                successes: mem.passed.len() as u32,
                attempts: mem.attempts,
                mastered,
                memory: mem.memory,
                recall,
                due,
                depth: topic.depth,
            },
        );
    }
    Ok(Progress { topics })
}

/// The next question to attempt. `None` means nothing is legal to teach or review.
pub fn next_question(
    graph: &Graph,
    attempts: &[Attempt],
    now: u64,
    target: f32,
) -> Result<Option<Next>, Error> {
    check_target(target)?;
    let memory = replay(graph, attempts, now)?;
    if let Some(topic_id) = open_topic(graph, &memory) {
        let topic = &graph.topics[topic_id];
        let mem = &memory[topic_id];
        let question = pick_teach(&topic.questions, mem.attempts, &mem.passed);
        return Ok(Some(Next {
            task: Task {
                topic: topic_id.to_string(),
                question,
                kind: Kind::Teach,
            },
            refreshes: Vec::new(),
            continuing: true,
        }));
    }

    // Replay orders by (t, input index). The previous attempt is that
    // last event, so a shuffled log still interleaves the same topic.
    let avoid = attempts
        .iter()
        .enumerate()
        .max_by_key(|(index, attempt)| (attempt.at, *index))
        .map(|(_, attempt)| graph.questions[&attempt.question].as_str());
    let mut candidates = Vec::new();
    for (id, topic) in &graph.topics {
        let mem = &memory[id];
        if let Some(known) = mem.memory {
            let recall = recall_at(known, now);
            if recall <= target {
                candidates.push(Candidate {
                    id: id.clone(),
                    kind: Kind::Review,
                    recall,
                    depth: topic.depth,
                    order: topic.order.clone(),
                    refreshes: refreshes(graph, &memory, id, now, target),
                });
            }
        } else if ready(graph, &memory, id) {
            candidates.push(Candidate {
                id: id.clone(),
                kind: Kind::Teach,
                recall: 0.0,
                depth: topic.depth,
                order: topic.order.clone(),
                refreshes: refreshes(graph, &memory, id, now, target),
            });
        }
    }
    if candidates.is_empty() {
        return Ok(None);
    }
    if let Some(previous) = avoid {
        if candidates.iter().any(|candidate| candidate.id != previous) {
            candidates.retain(|candidate| candidate.id != previous);
        }
    }
    candidates.sort_by(|left, right| {
        right
            .refreshes
            .len()
            .cmp(&left.refreshes.len())
            .then_with(|| match (left.kind, right.kind) {
                (Kind::Teach, Kind::Review) => std::cmp::Ordering::Less,
                (Kind::Review, Kind::Teach) => std::cmp::Ordering::Greater,
                _ => std::cmp::Ordering::Equal,
            })
            .then_with(|| right.recall.total_cmp(&left.recall))
            .then_with(|| by_authored_order(&left.order, &right.order))
            .then_with(|| left.depth.cmp(&right.depth))
            .then_with(|| left.id.cmp(&right.id))
    });
    let chosen = candidates.remove(0);
    let topic = &graph.topics[&chosen.id];
    let mem = &memory[&chosen.id];
    let question = if mem.memory.is_some() {
        pick_question(&topic.questions, mem.reviews)
    } else {
        pick_teach(&topic.questions, mem.attempts, &mem.passed)
    };
    Ok(Some(Next {
        task: Task {
            topic: chosen.id,
            question,
            kind: chosen.kind,
        },
        refreshes: chosen.refreshes,
        continuing: false,
    }))
}

struct Candidate {
    id: String,
    kind: Kind,
    recall: f32,
    depth: u32,
    order: Vec<u32>,
    refreshes: Vec<String>,
}

/// The author's order. A topic the author numbered comes before one they did
/// not. Two topics with no number are equal here, and depth decides.
fn by_authored_order(left: &[u32], right: &[u32]) -> std::cmp::Ordering {
    match (left.is_empty(), right.is_empty()) {
        (true, true) => std::cmp::Ordering::Equal,
        (true, false) => std::cmp::Ordering::Greater,
        (false, true) => std::cmp::Ordering::Less,
        (false, false) => left.cmp(right),
    }
}

fn replay(
    graph: &Graph,
    attempts: &[Attempt],
    now: u64,
) -> Result<BTreeMap<String, TopicMem>, Error> {
    let mut ordered: Vec<(usize, &Attempt)> = attempts.iter().enumerate().collect();
    ordered.sort_by_key(|(index, attempt)| (attempt.at, *index));
    let mut previous_t: Option<u64> = None;
    for (_, attempt) in &ordered {
        if let Some(prev) = previous_t {
            if attempt.at < prev {
                return Err(err("attempt times go backwards"));
            }
        }
        previous_t = Some(attempt.at);
        if attempt.at > now {
            return Err(err("attempt is later than now"));
        }
        check_score(attempt.score)?;
        if !graph.questions.contains_key(&attempt.question) {
            return Err(err(format!("unknown question '{}'", attempt.question)));
        }
    }

    let mut memory: BTreeMap<String, TopicMem> = graph
        .topics
        .keys()
        .map(|id| {
            (
                id.clone(),
                TopicMem {
                    passed: Vec::new(),
                    attempts: 0,
                    memory: None,
                    reviews: 0,
                },
            )
        })
        .collect();

    for (_, attempt) in ordered {
        let topic_id = &graph.questions[&attempt.question];
        let mastered = memory[topic_id].memory.is_some();
        if mastered {
            apply_explicit(&mut memory, topic_id, attempt.score, attempt.at);
            if attempt.score > 0.0 {
                apply_down(graph, &mut memory, topic_id, attempt.score, attempt.at);
            } else {
                apply_up(graph, &mut memory, topic_id, attempt.score, attempt.at);
            }
        } else {
            let pool = &graph.topics[topic_id].questions;
            let mem = memory.get_mut(topic_id).expect("topic exists");
            mem.attempts = mem.attempts.saturating_add(1);
            if attempt.score > 0.0 {
                // A repeat counts only once every question has a counted
                // success, so three counted successes cover three questions
                // whenever the topic has three.
                let standing = mem.passed.contains(&attempt.question);
                let covered = pool.iter().all(|question| mem.passed.contains(question));
                if !standing || covered {
                    mem.passed.push(attempt.question.clone());
                }
            } else {
                mem.passed.pop();
            }
            if mem.passed.len() >= PASSES as usize {
                mem.memory = Some(Memory {
                    strength: first_strength(),
                    last: attempt.at,
                });
            }
            if attempt.score > 0.0 {
                apply_down(graph, &mut memory, topic_id, attempt.score, attempt.at);
            }
        }
    }
    Ok(memory)
}

fn apply_explicit(memory: &mut BTreeMap<String, TopicMem>, id: &str, score: f32, t: u64) {
    let mem = memory.get_mut(id).expect("topic exists");
    let Some(known) = mem.memory.as_mut() else {
        return;
    };
    let recall = recall_at(*known, t);
    known.strength = update_strength(known.strength, recall, score);
    known.last = t;
    mem.reviews = mem.reviews.saturating_add(1);
}

fn apply_down(
    graph: &Graph,
    memory: &mut BTreeMap<String, TopicMem>,
    topic: &str,
    score: f32,
    t: u64,
) {
    for (earlier, weight) in weights_from(&graph.down, topic) {
        apply_implicit(memory, &earlier, score * weight, t);
    }
}

fn apply_up(
    graph: &Graph,
    memory: &mut BTreeMap<String, TopicMem>,
    earlier: &str,
    score: f32,
    t: u64,
) {
    for (later, weight) in weights_from(&graph.up, earlier) {
        apply_implicit(memory, &later, score * weight, t);
    }
}

fn apply_implicit(memory: &mut BTreeMap<String, TopicMem>, id: &str, score: f32, t: u64) {
    if score == 0.0 || !score.is_finite() {
        return;
    }
    let Some(mem) = memory.get_mut(id) else {
        return;
    };
    let Some(known) = mem.memory.as_mut() else {
        return;
    };
    *known = implicit(*known, score, t);
}

/// A practice credit or penalty at `t`.
///
/// A credit is that fraction of a review: strength grows by the credit, and
/// the clock moves the same fraction of the way from `last` to `t`. Recall is
/// then higher, so a second credit a minute later grows strength far less. A
/// credit of 1 is an explicit review. A penalty shrinks strength and leaves
/// the clock, so the topic comes due sooner.
fn implicit(known: Memory, score: f32, t: u64) -> Memory {
    let score = score.clamp(-1.0, 1.0);
    let strength = update_strength(known.strength, recall_at(known, t), score);
    let last = if score > 0.0 {
        let elapsed = t.saturating_sub(known.last);
        let moved = (elapsed as f64 * f64::from(score)).round() as u64;
        known.last.saturating_add(moved.min(elapsed))
    } else {
        known.last
    };
    Memory { strength, last }
}

fn refreshes(
    graph: &Graph,
    memory: &BTreeMap<String, TopicMem>,
    topic: &str,
    now: u64,
    target: f32,
) -> Vec<String> {
    let mut lifted = BTreeSet::new();
    if let Some(known) = memory[topic].memory {
        if recall_at(known, now) <= target {
            lifted.insert(topic.to_string());
        }
    }
    for (earlier, weight) in weights_from(&graph.down, topic) {
        let Some(known) = memory[&earlier].memory else {
            continue;
        };
        if recall_at(known, now) > target {
            continue;
        }
        let after = recall_at(implicit(known, weight.clamp(0.0, 1.0), now), now);
        if after > target {
            lifted.insert(earlier);
        }
    }
    lifted.into_iter().collect()
}

fn open_topic<'a>(graph: &'a Graph, memory: &BTreeMap<String, TopicMem>) -> Option<&'a str> {
    let mut best: Option<(&str, u32)> = None;
    for (id, topic) in &graph.topics {
        let mem = &memory[id];
        if mem.memory.is_some() || mem.attempts == 0 {
            continue;
        }
        let replace = best.is_none_or(|(_, previous)| mem.attempts >= previous);
        if replace {
            best = Some((topic.id.as_str(), mem.attempts));
        }
    }
    best.map(|(id, _)| id)
}

fn ready(graph: &Graph, memory: &BTreeMap<String, TopicMem>, id: &str) -> bool {
    graph.topics[id]
        .requires
        .iter()
        .all(|req| memory[req].memory.is_some())
}

fn weights_from(adj: &BTreeMap<String, Vec<(String, f32)>>, start: &str) -> BTreeMap<String, f32> {
    let mut best: BTreeMap<String, f32> = BTreeMap::new();
    let mut stack = vec![(start.to_string(), 1.0_f32)];
    while let Some((node, weight)) = stack.pop() {
        let Some(edges) = adj.get(&node) else {
            continue;
        };
        for (next, fraction) in edges {
            let combined = weight * fraction;
            if combined <= 0.0 {
                continue;
            }
            let improved = best.get(next).is_none_or(|old| combined > *old);
            if improved {
                best.insert(next.clone(), combined);
                stack.push((next.clone(), combined));
            }
        }
    }
    best
}

fn first_strength() -> f32 {
    FIRST_GAP_DAYS / (-FIRST_GAP_RECALL.ln())
}

fn recall_at(memory: Memory, now: u64) -> f32 {
    let elapsed_days = now.saturating_sub(memory.last) as f32 / DAY_SECONDS;
    (-elapsed_days / memory.strength).exp().clamp(0.0, 1.0)
}

fn update_strength(strength: f32, recall: f32, score: f32) -> f32 {
    let next = if score > 0.0 {
        strength * (1.0 + score * (1.0 - recall) * GROWTH)
    } else {
        let overdue = 1.0 + (1.0 - recall);
        strength * (1.0 + score * overdue * LAPSE)
    };
    if next.is_finite() {
        next.max(MIN_STRENGTH_DAYS)
    } else {
        strength
    }
}

fn pick_question(questions: &[String], index: u32) -> String {
    questions[(index as usize) % questions.len()].clone()
}

/// The rotation, skipping a question whose success already counts while
/// another question has none.
fn pick_teach(questions: &[String], attempts: u32, passed: &[String]) -> String {
    let start = (attempts as usize) % questions.len();
    (0..questions.len())
        .map(|offset| &questions[(start + offset) % questions.len()])
        .find(|question| !passed.contains(question))
        .unwrap_or(&questions[start])
        .clone()
}

fn check_target(target: f32) -> Result<(), Error> {
    if (0.5..=0.99).contains(&target) {
        Ok(())
    } else {
        Err(err("retention target must be from 0.5 through 0.99"))
    }
}

fn check_score(score: f32) -> Result<(), Error> {
    if score.is_finite() && (-1.0..=1.0).contains(&score) && score.abs() >= 1.0e-6 {
        Ok(())
    } else {
        Err(err("score must be from -1 through 1 and not 0"))
    }
}

fn ensure_acyclic<I, F, N>(nodes: I, mut outgoing: F, label: &str) -> Result<(), Error>
where
    I: IntoIterator<Item = String>,
    F: FnMut(&str) -> N,
    N: IntoIterator<Item = String>,
{
    let mut color: BTreeMap<String, u8> = BTreeMap::new();
    for node in nodes {
        if dfs_cycle(&node, &mut outgoing, &mut color)? {
            return Err(err(format!("{label} graph has a cycle at '{node}'")));
        }
    }
    Ok(())
}

fn dfs_cycle<F, N>(
    node: &str,
    outgoing: &mut F,
    color: &mut BTreeMap<String, u8>,
) -> Result<bool, Error>
where
    F: FnMut(&str) -> N,
    N: IntoIterator<Item = String>,
{
    match color.get(node).copied() {
        Some(1) => return Ok(true),
        Some(2) => return Ok(false),
        _ => {}
    }
    color.insert(node.to_string(), 1);
    let next: Vec<String> = outgoing(node).into_iter().collect();
    for child in next {
        if dfs_cycle(&child, outgoing, color)? {
            return Ok(true);
        }
    }
    color.insert(node.to_string(), 2);
    Ok(false)
}

fn depth_of(
    id: &str,
    topics: &BTreeMap<String, Topic>,
    memo: &mut BTreeMap<String, u32>,
    stack: &mut BTreeSet<String>,
) -> u32 {
    if let Some(depth) = memo.get(id) {
        return *depth;
    }
    if !stack.insert(id.to_string()) {
        return 0;
    }
    let depth = topics[id]
        .requires
        .iter()
        .map(|req| depth_of(req, topics, memo, stack).saturating_add(1))
        .max()
        .unwrap_or(0);
    stack.remove(id);
    memo.insert(id.to_string(), depth);
    depth
}

#[cfg(test)]
mod tests {
    use super::*;

    fn topic(id: &str, requires: &[&str], questions: &[&str]) -> TopicSpec {
        TopicSpec {
            id: id.to_string(),
            requires: requires.iter().map(|r| (*r).to_string()).collect(),
            questions: questions.iter().map(|q| (*q).to_string()).collect(),
            order: Vec::new(),
        }
    }

    fn pass(question: &str, t: u64) -> Attempt {
        Attempt {
            at: t,
            question: question.to_string(),
            score: 1.0,
        }
    }

    fn master(question: &str, start: u64) -> Vec<Attempt> {
        (0..PASSES)
            .map(|i| pass(question, start + u64::from(i)))
            .collect()
    }

    #[test]
    fn stays_on_a_stage_until_three_successes_then_changes_topic() {
        let graph = Graph::new(
            vec![topic("a", &[], &["a-q"]), topic("b", &[], &["b-q"])],
            vec![],
        )
        .unwrap();
        let mut log = Vec::new();
        for step in 0..3 {
            let chosen = next_question(&graph, &log, 1_000 + step, 0.9)
                .unwrap()
                .unwrap();
            assert_eq!(chosen.task.topic, "a");
            assert_eq!(chosen.task.question, "a-q");
            assert_eq!(chosen.task.kind, Kind::Teach);
            assert!(chosen.continuing || step == 0);
            log.push(pass("a-q", 1_000 + step));
        }
        let next = next_question(&graph, &log, 1_003, 0.9).unwrap().unwrap();
        assert_eq!(next.task.topic, "b");
        assert!(!next.continuing);
        let view = progress(&graph, &log, 1_003, 0.9).unwrap();
        assert!(view.topics["a"].mastered);
        assert!(!view.topics["a"].due);
        assert!(!view.topics["b"].mastered);
    }

    #[test]
    fn prerequisite_blocks_the_later_topic() {
        let graph = Graph::new(
            vec![
                topic("eq", &[], &["eq-q"]),
                topic("two", &["eq"], &["two-q"]),
                topic("both", &["two", "eq"], &["both-q"]),
            ],
            vec![],
        )
        .unwrap();
        let mut log = master("eq-q", 10);
        let next = next_question(&graph, &log, 20, 0.9).unwrap().unwrap();
        assert_eq!(next.task.topic, "two");
        log.extend(master("two-q", 30));
        let next = next_question(&graph, &log, 40, 0.9).unwrap().unwrap();
        assert_eq!(next.task.topic, "both");
    }

    #[test]
    fn a_single_success_does_not_master() {
        let graph = Graph::new(vec![topic("a", &[], &["q"])], vec![]).unwrap();
        let log = vec![pass("q", 5)];
        let view = progress(&graph, &log, 5, 0.9).unwrap();
        assert!(!view.topics["a"].mastered);
        assert_eq!(view.topics["a"].successes, 1);
    }

    #[test]
    fn first_review_is_due_a_day_after_mastery_and_not_before() {
        let graph = Graph::new(vec![topic("a", &[], &["q"])], vec![]).unwrap();
        let log = master("q", 0);
        let mastered_at = 2;
        let view = progress(&graph, &log, mastered_at + 3_600, 0.9).unwrap();
        assert!(view.topics["a"].mastered);
        assert!(!view.topics["a"].due);
        assert!(
            next_question(&graph, &log, mastered_at + 3_600, 0.9)
                .unwrap()
                .is_none()
        );
        let later = mastered_at + 86_400 + 60;
        let view = progress(&graph, &log, later, 0.9).unwrap();
        assert!(view.topics["a"].due);
        let chosen = next_question(&graph, &log, later, 0.9).unwrap().unwrap();
        assert_eq!(chosen.task.kind, Kind::Review);
        assert_eq!(chosen.task.topic, "a");
    }

    #[test]
    fn an_early_review_grows_strength_less_than_an_on_time_review() {
        let graph = Graph::new(vec![topic("a", &[], &["q"])], vec![]).unwrap();
        let base = master("q", 0);
        let mut early = base.clone();
        early.push(pass("q", 2 + 3_600));
        let mut on_time = base;
        on_time.push(pass("q", 2 + 86_400));
        let early_strength = progress(&graph, &early, 2 + 3_600, 0.9).unwrap().topics["a"]
            .memory
            .unwrap()
            .strength;
        let later_strength = progress(&graph, &on_time, 2 + 86_400, 0.9)
            .unwrap()
            .topics["a"]
            .memory
            .unwrap()
            .strength;
        assert!(later_strength > early_strength);
    }

    #[test]
    fn practice_lets_one_task_retire_due_prerequisites() {
        let graph = Graph::new(
            vec![
                topic("int", &[], &["int-q"]),
                topic("eq", &["int"], &["eq-q"]),
                topic("both", &["eq"], &["both-q"]),
            ],
            vec![
                PracticeSpec {
                    topic: "both".to_string(),
                    earlier: "eq".to_string(),
                    fraction: 1.0,
                },
                PracticeSpec {
                    topic: "both".to_string(),
                    earlier: "int".to_string(),
                    fraction: 1.0,
                },
            ],
        )
        .unwrap();
        let mut log = master("both-q", 0);
        log.extend(master("int-q", 10));
        log.extend(master("eq-q", 20));
        // A day after the last mastery, all three are due. The last attempt
        // was equality, so interleave leaves both-sides eligible. One review
        // of both-sides is a full practice of integers and equality.
        let now = 22 + 86_400 + 120;
        let chosen = next_question(&graph, &log, now, 0.9).unwrap().unwrap();
        assert_eq!(chosen.task.topic, "both");
        assert_eq!(chosen.task.kind, Kind::Review);
        assert!(chosen.refreshes.iter().any(|id| id == "int"));
        assert!(chosen.refreshes.iter().any(|id| id == "eq"));
        assert!(chosen.refreshes.iter().any(|id| id == "both"));
    }

    #[test]
    fn nearer_the_target_is_reviewed_before_a_collapsed_item() {
        let graph = Graph::new(
            vec![
                topic("fresh", &[], &["fresh-q"]),
                topic("old", &[], &["old-q"]),
                topic("other", &[], &["other-q"]),
            ],
            vec![],
        )
        .unwrap();
        let mut log = master("old-q", 0);
        let old_done = 2_u64;
        log.extend(master("fresh-q", old_done + 10 * 86_400));
        let fresh_done = old_done + 10 * 86_400 + 2;
        log.extend(master("other-q", fresh_done + 10));
        // `old` has decayed for about eleven days. `fresh` is about a day past
        // mastery. `other` was reviewed a few seconds ago, so it is not due.
        let now = fresh_done + 86_400 + 60;
        log.push(pass("other-q", now - 30));
        let view = progress(&graph, &log, now, 0.9).unwrap();
        assert!(view.topics["fresh"].due && view.topics["old"].due);
        assert!(!view.topics["other"].due);
        assert!(view.topics["fresh"].recall.unwrap() > view.topics["old"].recall.unwrap());
        let next = next_question(&graph, &log, now, 0.9).unwrap().unwrap();
        assert_eq!(next.task.topic, "fresh");
    }

    #[test]
    fn failing_a_mastered_skill_weakens_what_claims_to_practice_it() {
        let graph = Graph::new(
            vec![
                topic("eq", &[], &["eq-q"]),
                topic("both", &["eq"], &["both-q"]),
            ],
            vec![PracticeSpec {
                topic: "both".to_string(),
                earlier: "eq".to_string(),
                fraction: 1.0,
            }],
        )
        .unwrap();
        let mut log = master("eq-q", 0);
        log.extend(master("both-q", 10));
        let before = progress(&graph, &log, 12, 0.9).unwrap().topics["both"]
            .memory
            .unwrap()
            .strength;
        log.push(Attempt {
            at: 100,
            question: "eq-q".to_string(),
            score: -1.0,
        });
        let after = progress(&graph, &log, 100, 0.9).unwrap().topics["both"]
            .memory
            .unwrap()
            .strength;
        assert!(after < before);
    }

    #[test]
    fn three_different_questions_master_the_topic() {
        let graph = Graph::new(vec![topic("a", &[], &["q1", "q2", "q3"])], vec![]).unwrap();
        let log = vec![pass("q1", 1), pass("q2", 2), pass("q3", 3)];
        let view = progress(&graph, &log, 4, 0.9).unwrap();
        assert_eq!(view.topics["a"].successes, 3);
        assert!(view.topics["a"].mastered);
    }

    #[test]
    fn cycles_are_rejected() {
        let result = Graph::new(
            vec![
                topic("a", &["b"], &["aq"]),
                topic("b", &["a"], &["bq"]),
            ],
            vec![],
        );
        assert!(result.is_err());
        let result = Graph::new(
            vec![topic("a", &[], &["aq"]), topic("b", &[], &["bq"])],
            vec![
                PracticeSpec {
                    topic: "a".to_string(),
                    earlier: "b".to_string(),
                    fraction: 0.5,
                },
                PracticeSpec {
                    topic: "b".to_string(),
                    earlier: "a".to_string(),
                    fraction: 0.5,
                },
            ],
        );
        assert!(result.is_err());
    }

    #[test]
    fn the_same_log_always_picks_the_same_question() {
        let graph = Graph::new(vec![topic("a", &[], &["q1", "q2", "q3"])], vec![]).unwrap();
        let log = vec![pass("q1", 1)];
        let first = next_question(&graph, &log, 10, 0.9).unwrap();
        let second = next_question(&graph, &log, 10, 0.9).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.unwrap().task.question, "q2");
    }

    #[test]
    fn a_zero_score_is_rejected() {
        let graph = Graph::new(vec![topic("a", &[], &["q"])], vec![]).unwrap();
        let log = vec![Attempt {
            at: 1,
            question: "q".to_string(),
            score: 0.0,
        }];
        assert!(progress(&graph, &log, 2, 0.9).is_err());
    }

    #[test]
    fn the_same_attempts_in_any_order_pick_the_same_topic() {
        let graph = Graph::new(
            vec![topic("a", &[], &["a-q"]), topic("b", &[], &["b-q"])],
            vec![],
        )
        .unwrap();
        let mut log = master("a-q", 0);
        log.extend(master("b-q", 10));
        let now = 12 + 86_400 + 60;
        let reversed: Vec<_> = log.iter().rev().cloned().collect();
        let forward = next_question(&graph, &log, now, 0.9).unwrap().unwrap();
        let backward = next_question(&graph, &reversed, now, 0.9).unwrap().unwrap();
        assert_eq!(forward, backward);
        // The latest attempt is b, so interleave reviews a.
        assert_eq!(forward.task.topic, "a");
        assert_eq!(forward.task.kind, Kind::Review);
    }

    #[test]
    fn a_faded_prerequisite_still_leaves_the_next_topic_legal() {
        let graph = Graph::new(
            vec![
                topic("eq", &[], &["eq-q"]),
                topic("next", &["eq"], &["next-q"]),
            ],
            vec![],
        )
        .unwrap();
        let log = master("eq-q", 0);
        let now = 2 + 86_400 + 60;
        let view = progress(&graph, &log, now, 0.9).unwrap();
        assert!(view.topics["eq"].due);
        let chosen = next_question(&graph, &log, now, 0.9).unwrap().unwrap();
        assert_eq!(chosen.task.topic, "next");
        assert_eq!(chosen.task.kind, Kind::Teach);
    }

    #[test]
    fn practice_weight_is_the_best_product_along_the_path() {
        let graph = Graph::new(
            vec![
                topic("c", &[], &["c-q"]),
                topic("b", &[], &["b-q"]),
                topic("a", &[], &["a-q"]),
            ],
            vec![
                PracticeSpec {
                    topic: "a".to_string(),
                    earlier: "b".to_string(),
                    fraction: 0.5,
                },
                PracticeSpec {
                    topic: "b".to_string(),
                    earlier: "c".to_string(),
                    fraction: 0.5,
                },
            ],
        )
        .unwrap();
        let mut log = master("a-q", 0);
        log.extend(master("b-q", 10));
        log.extend(master("c-q", 20));
        let now = 22 + 86_400 + 120;
        let chosen = next_question(&graph, &log, now, 0.9).unwrap().unwrap();
        assert_eq!(chosen.task.topic, "a");
        assert!(chosen.refreshes.iter().any(|id| id == "c"));
        assert!(chosen.refreshes.iter().any(|id| id == "b"));
    }

    #[test]
    fn implicit_practice_does_not_create_mastery() {
        let graph = Graph::new(
            vec![
                topic("skill", &[], &["skill-q"]),
                topic("doing", &[], &["doing-q"]),
            ],
            vec![PracticeSpec {
                topic: "doing".to_string(),
                earlier: "skill".to_string(),
                fraction: 1.0,
            }],
        )
        .unwrap();
        let log = master("doing-q", 0);
        let view = progress(&graph, &log, 3, 0.9).unwrap();
        assert!(view.topics["doing"].mastered);
        assert!(!view.topics["skill"].mastered);
        assert!(view.topics["skill"].memory.is_none());
    }

    #[test]
    fn a_successful_lesson_strengthens_a_mastered_skill_and_a_miss_does_not() {
        let graph = Graph::new(
            vec![
                topic("eq", &[], &["eq-q"]),
                topic("both", &["eq"], &["both-q"]),
            ],
            vec![PracticeSpec {
                topic: "both".to_string(),
                earlier: "eq".to_string(),
                fraction: 1.0,
            }],
        )
        .unwrap();
        let base = master("eq-q", 0);
        let before = progress(&graph, &base, 50, 0.9).unwrap().topics["eq"]
            .memory
            .unwrap()
            .strength;
        let mut hit = base.clone();
        hit.push(pass("both-q", 50));
        let mut miss = base;
        miss.push(Attempt {
            at: 50,
            question: "both-q".to_string(),
            score: -1.0,
        });
        let after_hit = progress(&graph, &hit, 50, 0.9).unwrap();
        let after_miss = progress(&graph, &miss, 50, 0.9).unwrap();
        assert!(after_hit.topics["eq"].memory.unwrap().strength > before);
        assert_eq!(after_miss.topics["eq"].memory.unwrap().strength, before);
        assert!(!after_hit.topics["both"].mastered);
        // A full-weight credit is a whole review, so the clock is at the attempt.
        assert_eq!(after_hit.topics["eq"].memory.unwrap().last, 50);
        assert_eq!(after_miss.topics["eq"].memory.unwrap().last, 2);
    }

    fn fail(question: &str, t: u64) -> Attempt {
        Attempt {
            at: t,
            question: question.to_string(),
            score: -1.0,
        }
    }

    #[test]
    fn a_practice_credit_moves_the_clock_by_its_fraction() {
        let graph = Graph::new(
            vec![
                topic("eq", &[], &["eq-q"]),
                topic("both", &["eq"], &["both-q"]),
            ],
            vec![PracticeSpec {
                topic: "both".to_string(),
                earlier: "eq".to_string(),
                fraction: 0.25,
            }],
        )
        .unwrap();
        let mut log = master("eq-q", 0);
        log.push(pass("both-q", 402));
        let view = progress(&graph, &log, 402, 0.9).unwrap();
        // Mastered at 2, credited at 402: a quarter of 400 seconds.
        assert_eq!(view.topics["eq"].memory.unwrap().last, 102);
    }

    #[test]
    fn three_quick_credits_are_worth_no_more_than_three_quick_reviews() {
        let graph = Graph::new(
            vec![
                topic("eq", &[], &["e1", "e2", "e3"]),
                topic("both", &["eq"], &["b1", "b2", "b3"]),
            ],
            vec![PracticeSpec {
                topic: "both".to_string(),
                earlier: "eq".to_string(),
                fraction: 0.75,
            }],
        )
        .unwrap();
        let day = 86_400;
        let base = vec![pass("e1", 0), pass("e2", 1), pass("e3", 2)];
        let strength = |log: &[Attempt]| {
            progress(&graph, log, day + 100, 0.9).unwrap().topics["eq"]
                .memory
                .unwrap()
                .strength
        };
        let mut taught = base.clone();
        taught.extend([pass("b1", day), pass("b2", day + 20), pass("b3", day + 40)]);
        let mut reviewed = base.clone();
        reviewed.extend([pass("e1", day), pass("e2", day + 20), pass("e3", day + 40)]);
        let mut once = base;
        once.push(pass("e1", day));
        assert!(strength(&taught) <= strength(&reviewed));
        // The second and third credit add little to the first.
        assert!(strength(&taught) < strength(&once) * 1.1);
    }

    #[test]
    fn a_miss_takes_back_the_latest_counted_success() {
        let graph = Graph::new(vec![topic("a", &[], &["q1", "q2", "q3"])], vec![]).unwrap();
        let mut log = vec![pass("q1", 1), pass("q2", 2), fail("q3", 3)];
        let view = progress(&graph, &log, 4, 0.9).unwrap();
        assert_eq!(view.topics["a"].successes, 1);
        assert_eq!(view.topics["a"].attempts, 3);
        log.extend([pass("q2", 4), pass("q3", 5)]);
        let view = progress(&graph, &log, 6, 0.9).unwrap();
        assert!(view.topics["a"].mastered);
        // Three misses first, then three passes, still masters.
        let log = vec![
            fail("q1", 1),
            fail("q2", 2),
            fail("q3", 3),
            pass("q1", 4),
            pass("q2", 5),
        ];
        assert!(!progress(&graph, &log, 6, 0.9).unwrap().topics["a"].mastered);
    }

    #[test]
    fn repeating_one_question_does_not_master_a_topic_with_others() {
        let graph = Graph::new(vec![topic("a", &[], &["q1", "q2", "q3"])], vec![]).unwrap();
        let log = vec![pass("q1", 1), pass("q1", 2), pass("q1", 3), pass("q1", 4)];
        let view = progress(&graph, &log, 5, 0.9).unwrap();
        assert_eq!(view.topics["a"].successes, 1);
        assert!(!view.topics["a"].mastered);
        // The scheduler offers a question that can still count.
        let next = next_question(&graph, &log, 5, 0.9).unwrap().unwrap();
        assert_eq!(next.task.question, "q2");
        // With two questions, a repeat counts once both have a success.
        let graph = Graph::new(vec![topic("a", &[], &["q1", "q2"])], vec![]).unwrap();
        let log = vec![pass("q1", 1), pass("q2", 2), pass("q1", 3)];
        assert!(progress(&graph, &log, 4, 0.9).unwrap().topics["a"].mastered);
    }

    #[test]
    fn an_unfinished_topic_is_continued_ahead_of_a_due_review() {
        let graph = Graph::new(
            vec![topic("a", &[], &["a-q"]), topic("b", &[], &["b-q"])],
            vec![],
        )
        .unwrap();
        let mut log = master("b-q", 0);
        log.push(pass("a-q", 10));
        let now = 10 + 86_400;
        let chosen = next_question(&graph, &log, now, 0.9).unwrap().unwrap();
        assert_eq!(chosen.task.topic, "a");
        assert_eq!(chosen.task.kind, Kind::Teach);
        assert!(chosen.continuing);
        assert!(chosen.refreshes.is_empty());
        let view = progress(&graph, &log, now, 0.9).unwrap();
        assert!(view.topics["b"].due);
    }

    #[test]
    fn the_retention_target_does_not_change_strength() {
        let graph = Graph::new(vec![topic("a", &[], &["q"])], vec![]).unwrap();
        let log = master("q", 0);
        let low = progress(&graph, &log, 100, 0.5).unwrap();
        let high = progress(&graph, &log, 100, 0.99).unwrap();
        assert_eq!(low.topics["a"].memory, high.topics["a"].memory);
    }

    #[test]
    fn a_topic_without_questions_is_rejected() {
        let result = Graph::new(vec![topic("a", &[], &[])], vec![]);
        assert!(result.is_err());
    }

    #[test]
    fn the_authored_order_decides_between_topics_that_are_equally_ready() {
        let numbered = |id: &str, order: &[u32]| TopicSpec {
            order: order.to_vec(),
            ..topic(id, &[], &[&format!("{id}-q")])
        };
        // By name alone `apples` would come first. The author put it second.
        let graph = Graph::new(
            vec![numbered("apples", &[2]), numbered("zebras", &[1]), numbered("loose", &[])],
            vec![],
        )
        .unwrap();
        let first = next_question(&graph, &[], 10, 0.9).unwrap().unwrap();
        assert_eq!(first.task.topic, "zebras");
        // A prerequisite still wins over a number.
        let graph = Graph::new(
            vec![
                TopicSpec { order: vec![1], ..topic("late", &["early"], &["late-q"]) },
                numbered("early", &[2]),
            ],
            vec![],
        )
        .unwrap();
        let first = next_question(&graph, &[], 10, 0.9).unwrap().unwrap();
        assert_eq!(first.task.topic, "early");
    }

    #[test]
    fn a_duplicate_question_is_rejected() {
        let result = Graph::new(
            vec![topic("a", &[], &["q"]), topic("b", &[], &["q"])],
            vec![],
        );
        assert!(result.is_err());
    }
}
