//! `parameter.lock`: the history of a course's topic names, Course format 7,
//! section 9.
//!
//! A topic's name is its path, so moving a topic's folder changes its name.
//! The lock file records what became of each name that left the course, so
//! a tool can join a learner's old answers to the topics they are about now.
//! It also keeps the topics as they were when it was last written, so the
//! next change can be told apart: which names are gone, which are new, and
//! which of those are the same topic, moved.
//!
//! One kind of record says everything: a name became some names. One name is
//! a rename, several are a split, several old names becoming the same one is
//! a merge, and none is a removal. The file is written by `parameter lock`
//! and is not edited by hand.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::parse::valid_id;

/// The lock file, beside `parameter.toml`.
pub const LOCK: &str = "parameter.lock";

/// What became of one topic name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    pub from: String,
    /// The names it became. Empty when the topic was removed.
    pub to: Vec<String>,
}

/// A course's `parameter.lock`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct History {
    /// What became of each name that left the course, oldest first.
    pub moved: Vec<Moved>,
    /// The topics when the file was last written: each topic's name, and the
    /// names of its questions under it.
    pub topics: BTreeMap<String, Vec<String>>,
}

/// How the course differs from the topics the lock file last recorded.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Changes {
    /// Names the lock file recorded that are no longer topics.
    pub gone: Vec<String>,
    /// Topics the lock file has not recorded.
    pub new: Vec<String>,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        self.gone.is_empty() && self.new.is_empty()
    }
}

/// What a gone topic most likely became, judged from its questions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guess {
    pub from: String,
    pub to: Vec<String>,
    /// True when the guess is certain enough to record without asking: every
    /// question the topic had is in one new topic, and no other gone topic
    /// claims it.
    pub sure: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LockToml {
    #[serde(default)]
    moved: Vec<MovedToml>,
    #[serde(default)]
    topics: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MovedToml {
    from: String,
    to: Vec<String>,
}

impl History {
    /// Read the course's lock file. `None` when it has none.
    pub fn read(root: &Path) -> Result<Option<History>, String> {
        let path = root.join(LOCK);
        if !path.is_file() {
            return Ok(None);
        }
        let text = fs::read_to_string(&path).map_err(|error| format!("{LOCK} could not be read: {error}"))?;
        History::parse(&text).map(Some)
    }

    pub fn parse(text: &str) -> Result<History, String> {
        let parsed: LockToml =
            toml::from_str(text).map_err(|error| format!("{LOCK} is not a lock file: {}", error.message()))?;
        Ok(History {
            moved: parsed
                .moved
                .into_iter()
                .map(|moved| Moved {
                    from: moved.from,
                    to: moved.to,
                })
                .collect(),
            topics: parsed.topics,
        })
    }

    /// The file's text. It is written the same way every time, sorted and one
    /// line to a topic, so a change to it reads clearly in a diff.
    pub fn render(&self) -> String {
        let mut out = String::new();
        out.push_str(
            "# The history of this course's topic names, so that a learner's progress\n\
             # follows a topic that moves. Written by `parameter lock`. Do not edit it\n\
             # by hand, and commit it with the course.\n",
        );
        if !self.moved.is_empty() {
            out.push_str("\n# What became of each topic name that left the course, oldest first.\n");
            for moved in &self.moved {
                let _ = write!(
                    out,
                    "\n[[moved]]\nfrom = {}\nto = [{}]\n",
                    quote(&moved.from),
                    list(&moved.to)
                );
            }
        }
        out.push_str("\n# The topics when this file was last written, with their questions.\n[topics]\n");
        for (topic, questions) in &self.topics {
            let _ = writeln!(out, "{} = [{}]", quote(topic), list(questions));
        }
        out
    }

    /// Problems with the file itself, against the course's topics now.
    pub fn problems(&self, current: &BTreeSet<String>) -> Vec<String> {
        let mut problems = Vec::new();
        let known: BTreeSet<&str> = current
            .iter()
            .map(String::as_str)
            .chain(self.moved.iter().map(|moved| moved.from.as_str()))
            .chain(self.topics.keys().map(String::as_str))
            .collect();
        for moved in &self.moved {
            for name in std::iter::once(&moved.from).chain(&moved.to) {
                if !valid_id(name) {
                    problems.push(format!("`{name}` is not a topic name"));
                }
            }
            for name in &moved.to {
                if !known.contains(name.as_str()) {
                    problems.push(format!(
                        "it says `{}` became `{name}`, which is not a topic and never was",
                        moved.from
                    ));
                }
            }
            if moved.to.contains(&moved.from) {
                problems.push(format!("it says `{}` became itself", moved.from));
            }
        }
        for (topic, questions) in &self.topics {
            if !valid_id(topic) || questions.iter().any(|question| !valid_id(question)) {
                problems.push(format!("its record of `{topic}` has a name that is not usable"));
            }
        }
        problems
    }

    /// The names the course has now that the history says once meant
    /// something else. Their old answers count for them.
    pub fn reused(&self, current: &BTreeSet<String>) -> Vec<String> {
        let mut reused: Vec<String> = self
            .moved
            .iter()
            .filter(|moved| current.contains(&moved.from) && !self.topics.contains_key(&moved.from))
            .map(|moved| moved.from.clone())
            .collect();
        reused.dedup();
        reused
    }

    /// What has changed since the file was last written.
    pub fn changes(&self, snapshot: &BTreeMap<String, Vec<String>>) -> Changes {
        Changes {
            gone: self
                .topics
                .keys()
                .filter(|name| !snapshot.contains_key(*name))
                .cloned()
                .collect(),
            new: snapshot
                .keys()
                .filter(|name| !self.topics.contains_key(*name))
                .cloned()
                .collect(),
        }
    }

    /// Whether the history says anything about `name`.
    pub fn knows(&self, name: &str) -> bool {
        self.moved.iter().any(|moved| moved.from == name)
    }

    /// The topics of the course now that a name stands for: the name itself
    /// when it is a topic, or else every topic the history leads it to. Empty
    /// for a name that was removed or that the history does not know.
    pub fn resolve(&self, name: &str, current: &BTreeSet<String>) -> Vec<String> {
        let mut found = Vec::new();
        let mut seen = BTreeSet::new();
        self.follow(name, current, &mut seen, &mut found);
        found
    }

    fn follow(&self, name: &str, current: &BTreeSet<String>, seen: &mut BTreeSet<String>, found: &mut Vec<String>) {
        if current.contains(name) {
            if !found.iter().any(|topic| topic == name) {
                found.push(name.to_string());
            }
            return;
        }
        if !seen.insert(name.to_string()) {
            return;
        }
        for moved in self.moved.iter().filter(|moved| moved.from == name) {
            for next in &moved.to {
                self.follow(next, current, seen, found);
            }
        }
    }

    /// What each gone topic most likely became, from where its questions are
    /// now. A topic's question folders usually move with it, so a topic whose
    /// questions are all in one new topic is that topic, renamed.
    pub fn guess(&self, changes: &Changes, snapshot: &BTreeMap<String, Vec<String>>) -> Vec<Guess> {
        let mut guesses = Vec::new();
        for gone in &changes.gone {
            let before: BTreeSet<&str> = self.topics[gone].iter().map(String::as_str).collect();
            if before.is_empty() {
                continue;
            }
            // Where its questions are now, by topic, most first.
            let mut places: Vec<(&String, usize)> = snapshot
                .iter()
                .map(|(topic, questions)| {
                    (
                        topic,
                        questions
                            .iter()
                            .filter(|question| before.contains(question.as_str()))
                            .count(),
                    )
                })
                .filter(|(_, shared)| *shared > 0)
                .collect();
            places.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(right.0)));
            let Some(&(best, shared)) = places.first() else {
                continue;
            };
            let found: usize = places.iter().map(|(_, shared)| shared).sum();
            let only_place = places.len() == 1;
            let whole = shared == before.len();
            let new = changes.new.contains(best);
            // A name made only of digits is too common to tell topics apart.
            let telling = before
                .iter()
                .filter(|name| !name.chars().all(|c| c.is_ascii_digit()))
                .count()
                > 0;
            if only_place {
                guesses.push(Guess {
                    from: gone.clone(),
                    to: vec![best.clone()],
                    sure: whole && new && telling,
                });
            } else if found * 2 >= before.len() {
                // Spread over several topics: most likely a split.
                guesses.push(Guess {
                    from: gone.clone(),
                    to: places.iter().map(|(topic, _)| (*topic).clone()).collect(),
                    sure: false,
                });
            }
        }
        // Two gone topics that both seem to be one new topic are not sure.
        let mut claims: BTreeMap<String, usize> = BTreeMap::new();
        for guess in &guesses {
            for to in &guess.to {
                *claims.entry(to.clone()).or_default() += 1;
            }
        }
        for guess in &mut guesses {
            if guess.to.iter().any(|to| claims[to] > 1) {
                guess.sure = false;
            }
        }
        guesses
    }

    /// Record `moved`, and the course as it is now.
    pub fn record(&mut self, moved: Vec<Moved>, snapshot: BTreeMap<String, Vec<String>>) {
        self.moved.extend(moved);
        self.topics = snapshot;
    }
}

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn list(items: &[String]) -> String {
    items.iter().map(|item| quote(item)).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    fn topics(items: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
        items
            .iter()
            .map(|(topic, questions)| (topic.to_string(), questions.iter().map(|q| q.to_string()).collect()))
            .collect()
    }

    #[test]
    fn a_name_is_followed_through_renames_splits_and_removals() {
        let history = History {
            moved: vec![
                Moved {
                    from: "frame".into(),
                    to: vec!["intervals/frame".into()],
                },
                Moved {
                    from: "intervals/frame".into(),
                    to: vec!["frame-low".into(), "frame-high".into()],
                },
                Moved {
                    from: "old".into(),
                    to: vec![],
                },
            ],
            topics: BTreeMap::new(),
        };
        let current = names(&["frame-low", "frame-high", "octave"]);
        assert_eq!(history.resolve("frame", &current), vec!["frame-low", "frame-high"]);
        assert_eq!(history.resolve("octave", &current), vec!["octave"]);
        assert!(history.resolve("old", &current).is_empty());
        assert!(history.resolve("never", &current).is_empty());
        assert!(history.problems(&current).is_empty());
    }

    #[test]
    fn a_name_that_moved_back_is_itself_again() {
        let history = History {
            moved: vec![
                Moved {
                    from: "frame".into(),
                    to: vec!["intervals/frame".into()],
                },
                Moved {
                    from: "intervals/frame".into(),
                    to: vec!["frame".into()],
                },
            ],
            topics: BTreeMap::new(),
        };
        let current = names(&["frame"]);
        assert_eq!(history.resolve("intervals/frame", &current), vec!["frame"]);
        assert_eq!(history.resolve("frame", &current), vec!["frame"]);
    }

    #[test]
    fn a_topic_whose_questions_moved_with_it_is_guessed_for_sure() {
        let history = History {
            moved: vec![],
            topics: topics(&[
                ("frame", &["middle-note", "which-stack"]),
                ("equality", &["balance", "both-sides", "claim"]),
                ("numbers", &["01", "02"]),
                ("octave", &["up"]),
            ]),
        };
        let now = topics(&[
            ("intervals/frame", &["middle-note", "which-stack"]),
            ("balance", &["balance"]),
            ("sides", &["both-sides", "claim"]),
            ("counting", &["01", "02"]),
            ("octave", &["up"]),
        ]);
        let changes = history.changes(&now);
        assert_eq!(changes.gone, vec!["equality", "frame", "numbers"]);
        let guesses = history.guess(&changes, &now);
        let of = |name: &str| guesses.iter().find(|guess| guess.from == name).cloned();
        assert_eq!(
            of("frame").map(|g| (g.to, g.sure)),
            Some((vec!["intervals/frame".to_string()], true))
        );
        let split = of("equality").unwrap();
        assert_eq!(split.to, vec!["sides", "balance"]);
        assert!(!split.sure);
        // Questions named only by numbers say too little to be sure.
        assert!(!of("numbers").unwrap().sure);
    }

    #[test]
    fn the_file_reads_back_as_it_was_written() {
        let history = History {
            moved: vec![Moved {
                from: "frame".into(),
                to: vec!["intervals/frame".into()],
            }],
            topics: topics(&[("intervals/frame", &["middle-note"]), ("octave", &["up"])]),
        };
        assert_eq!(History::parse(&history.render()).unwrap(), history);
        assert!(History::parse("[topics]\nbad = 1\n").is_err());
        assert!(History::parse("version = 1\n").is_err());
    }

    #[test]
    fn a_record_that_leads_nowhere_is_a_problem() {
        let history = History {
            moved: vec![Moved {
                from: "frame".into(),
                to: vec!["nowhere".into()],
            }],
            topics: BTreeMap::new(),
        };
        let problems = history.problems(&names(&["octave"]));
        assert!(problems[0].contains("not a topic and never was"), "{problems:?}");
    }
}
