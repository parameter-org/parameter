---
title: Scheduler
description: Why the scheduler chooses the question it does. This page is design, not a second protocol.
---

This page explains the scheduler. The requirements are the [course layout](/protocol/graph/), the [attempt log](/protocol/attempts/), and the [app](/protocol/app/). Where this page and those pages disagree, those pages are the ones `crates/anneal-core` implements.

The scheduler is a pure function in `crates/anneal-core/src/scheduler.rs`. Same graph, same attempt log, same clock, same retention target: same question. There is no random source.

## Two parts

**Memory is FSRS.** How a memory grows with a review, how it fades with time, and what a rating means are all [FSRS](https://github.com/open-spaced-repetition/fsrs-rs), through the `fsrs` crate with its default parameters. The library has no formula of its own. A topic is one FSRS card, an attempt is one FSRS review, and the four ratings are FSRS's four.

**The graph is ours.** FSRS schedules cards that have nothing to do with each other. A course is a graph, and three things come from that, which this file adds:

- which topic may be taught next
- when a topic counts as learned
- what a practice edge does

Everything else on this page is about those three.

## What FSRS is given, and what it gives back

A review is a rating and the time since the last review of that card. FSRS keeps two numbers per card. Stability is how many days it takes for recall to fall to 90%. Difficulty runs from 1 to 10. From those and the time elapsed it gives the chance of recall now, and how many days until recall falls to any target.

| The scheduler asks | FSRS call |
| --- | --- |
| the memory after a review | `memory_state`, stepping one review from the current state |
| recall now | `current_retrievability` |
| days until recall reaches the target | `interval_at_retrievability` |

The retention target is FSRS's desired retention. It is the person's, it lies in `0.5..=0.99`, and it changes when a topic is due and nothing about the memory.

The parameters are FSRS's defaults. FSRS can fit them to a person from their review history, and the attempt log is that history in the form its optimizer reads: a card, a time, and a rating from 1 to 4. Fitting is not done yet.

## Learned

FSRS gives a card a memory at its first review and has no notion of the card being taught. A course needs one, because a topic unlocks the topics that require it.

A topic is learned after three counted successes. A recall, any rating but Again, counts, unless its question already has a counted success while another question of the topic has none. Again takes the newest counted success back. So three successes cover three different questions when the topic has three, and a miss costs one success and not all of them.

Three comes from Rawson and Dunlosky (2011), who set an initial criterion of three correct recalls before spacing began. Counting misses comes from the work on mastery criteria: a count that ignores misses passes someone who answers at chance, and one that clears itself on every miss throws away real evidence when answers are noisy (Pelánek, 2018). Taking one back sits between the two.

The attempts made while a topic is being learned are FSRS reviews like any other. By the time a topic is learned its memory already reflects them, including the misses.

## Prerequisites

`requires` is the set of topics that must be learned before this one may be taught. Several are AND. It is a gate on what is taught next and nothing else. It carries no credit.

A prerequisite that has faded is still learned. It is due, and it does not lock anything.

## Practice edges

A practice edge says that a recall on this topic is also a review of an earlier one. When the later topic is answered with any rating but Again, each earlier topic it names gets an FSRS review, rated Good, at that moment.

That is all an edge is, and the choices in it are deliberate.

**It is a whole review, not a fraction of one.** An earlier version gave an edge a weight and scaled the review by it. FSRS has no scaled review, and the people who label prerequisites agree on whether an edge exists and stop agreeing when asked how strong it is. So an edge is yes or no. The author names an earlier topic only when every question here exercises it.

**It is an ordinary review, so FSRS handles the timing.** Three questions on a new topic, in one sitting, are three reviews of what it practices, seconds apart. FSRS gives very little for a review that follows another so closely. `practice_is_an_ordinary_review_and_three_in_a_row_are_not_three_spaced_ones` checks that teaching the later topic does to the earlier one exactly what reviewing the earlier one three times would, and that the second and third add little.

**It does not carry on.** If C practices B and B practices A, a recall on C reviews B and not A. A chain of edges would otherwise keep a foundation reviewed forever by work that is far from it. `a_practice_edge_does_not_carry_on_through_another` checks this.

**A miss reviews nothing else.** A wrong answer on a later topic says little about an earlier one, and FSRS's only rating for a miss is Again, which is a strong claim to make about a topic that was not asked.

**It cannot teach.** A topic that is not learned is not reviewed through an edge, so an edge cannot stand in for teaching a topic or unlock what requires it.

Math Academy's public account describes the same two graphs, with weighted edges and with misses flowing the other way. This is the same idea with the weights and the reverse flow removed, because FSRS has no place to put them.

## How `next_question` chooses

1. If a topic has been started and is not learned, continue it. This hold lasts until it is learned, including across sessions, because it is replayed from the log. A due review of another topic waits.
2. Otherwise collect candidates: a learned topic that is due is a review, and a topic that is not learned, whose prerequisites all are, is a teach.
3. If the topic of the latest attempt is a candidate and another candidate exists, drop it.
4. Sort by how many due topics a recall would review, descending, then teach before review, then higher recall, then the order the author numbered the topics in, then shallower depth, then topic name. Take the first.
5. A teach asks the next question in rotation that can still count. A review asks `questions[reviews % len]`.

What that order does, on purpose:

- A review that covers two due topics, itself and one it practices, comes before one that covers only itself. That is the saving a practice edge buys.
- At an equal count, a new topic comes before a review, so teaching is not starved by a backlog of single reviews.
- Among reviews, the one nearer the target comes first. A topic that has collapsed stays due and is reached in turn.
- The topic just answered is set aside once, so two topics are interleaved.
- A started topic is finished before anything else.

What it takes from learning research:

- **Retrieval, spaced.** Practice testing and distributed practice are the high-utility techniques in Dunlosky and colleagues (2013). The log holds only produced attempts.
- **Finish the new procedure, then switch.** Rohrer, Dedrick, and Stershic (2015) found interleaving beats blocking. The scheduler stays on a topic until it is learned and then leaves it.
- **Examples, then the attempt.** Sweller and Cooper (1985). The lesson is shown the first time a topic comes up, before its first question, and writes nothing.
- **Do not let new topics outrun review.** Reddy and colleagues (2016) describe a tipping point when new items arrive faster than reviews can be kept up. The count in step 4 is the brake. There is no cap on new topics in a session.

## What the stress tests can and cannot see

`crates/anneal-core/tests/graph_stress.rs` drives `next_question` and `progress` from the outside.

Equivalent probes are not enforced. `a_mixed_question_pool_can_master_a_skill_it_never_tested` answers three questions that test one thing, in a topic whose fourth question tests another, and the topic is learned. Authors have to make the questions of a topic equivalent. The scheduler cannot check.

A learner is not the model. `our_schedule_reviews_a_foreign_learner_late` runs a learner whose memory follows other rules. Across 240 reviews given when FSRS's defaults predicted recall of 0.898, the learner's own chance of recall averaged 0.735, and they recalled 75% of the time. Default parameters are an average over many people. Fitting them to one person's log is what closes that gap, and it is not done yet.

A gate that never shows a locked topic cannot be found wrong from the log. `a_false_order_is_invisible_until_a_probe_bypasses_the_gate` records that. With a `requires` edge that was not needed, the later topic had no attempts before the earlier one was learned, and the run had 1 failure. Without the edge, it was taught first and failed 71 times in 80 attempts. A probe that shows a locked topic without teaching it would audit an edge. There is no such record.

Replay is cheap, and it is done once. A review is one step of the FSRS model, about half a microsecond, and a practice edge reviews only the topics it names, so the cost of an attempt does not grow with the depth of the course. An open course keeps the replayed log as a `Replay` and adds each new attempt to it, so a step or an answer costs the same with a hundred attempts in the log as with a hundred thousand. `adding_an_attempt_is_the_same_as_replaying_the_log_with_it` checks that the kept replay is exactly what a fresh one would be.

`cargo run --release -p anneal-core --example bench` writes courses and logs of several sizes and times the parts a learner waits on. On 2026-12-02, on an Apple M-series laptop:

| Topics | Attempts | Open the course | Build components | Next step | Answer and next step |
| --- | --- | --- | --- | --- | --- |
| 50 | 1,000 | 5 ms | 1 ms | 0.04 ms | 11 ms |
| 500 | 10,000 | 51 ms | 11 ms | 0.5 ms | 15 ms |
| 500 | 100,000 | 94 ms | 11 ms | 0.5 ms | 21 ms |
| 2,000 | 100,000 | 258 ms | 48 ms | 2 ms | 20 ms |

Opening is reading every file of the course, then one replay. An answer is almost all the write to disk: the line is flushed before the answer counts.

## Public API

Exported from `anneal_core`:

```rust
pub const PASSES: u32 = 3;

pub enum Rating { Again = 1, Hard = 2, Good = 3, Easy = 4 }

pub fn progress(graph: &Graph, attempts: &[Attempt], now: u64, target: f32)
    -> Result<Progress, Error>;

pub fn next_question(graph: &Graph, attempts: &[Attempt], now: u64, target: f32)
    -> Result<Option<Next>, Error>;

// The same two, over a log that is replayed once and then added to.
impl Replay {
    pub fn new(graph: &Graph, attempts: &[Attempt]) -> Result<Replay, Error>;
    pub fn push(&mut self, graph: &Graph, attempt: &Attempt) -> Result<(), Error>;
    pub fn progress(&self, graph: &Graph, now: u64, target: f32) -> Result<Progress, Error>;
    pub fn next_question(&self, graph: &Graph, now: u64, target: f32) -> Result<Option<Next>, Error>;
}
```

```rust
let graph = Graph::new(
    vec![TopicSpec {
        id: "solving/one-step".into(),
        requires: vec!["foundations/equality".into()],
        questions: vec!["solving/one-step/01".into(), "solving/one-step/02".into()],
        order: vec![2, 1],
    }],
    vec![PracticeSpec {
        topic: "solving/one-step".into(),
        earlier: "foundations/equality".into(),
    }],
)?;
let next = next_question(&graph, &log, now, 0.9)?;
```

## Tests that hold the policy

In `scheduler.rs`:

| Test | Rule |
| --- | --- |
| `the_memory_is_the_fsrs_state_for_the_same_reviews` | The memory is what the FSRS library gives for the same reviews |
| `adding_an_attempt_is_the_same_as_replaying_the_log_with_it` | A kept replay holds nothing the log does not |
| `a_harder_rating_leaves_a_weaker_memory` | Again, Hard, Good, Easy, in that order |
| `an_early_review_grows_stability_less_than_an_on_time_review` | Timing is FSRS's |
| `a_learned_topic_comes_due_when_recall_reaches_the_target` | Due is the target, and a lower target waits longer |
| `the_retention_target_does_not_change_memory` | The target is a threshold |
| `a_single_success_does_not_learn_a_topic` | One success is not learned, and a topic that is not learned is never due |
| `three_different_questions_learn_the_topic` | Any recall counts, on any of the topic's questions |
| `a_miss_takes_back_the_latest_counted_success` | Again removes one counted success |
| `repeating_one_question_does_not_learn_a_topic_with_others` | Three counted successes cover three questions |
| `stays_on_a_topic_until_three_successes_then_changes_topic` | A started topic is finished, then left |
| `an_unfinished_topic_is_continued_ahead_of_a_due_review` | The hold comes before a due review |
| `a_prerequisite_blocks_the_later_topic` | `requires` is an AND gate |
| `a_faded_prerequisite_still_leaves_the_next_topic_ready` | Due does not lock |
| `a_recall_reviews_the_earlier_topics_it_practices` | An edge is a review, and one review can cover several due topics |
| `a_practice_edge_does_not_carry_on_through_another` | Only the named topics |
| `practice_is_an_ordinary_review_and_three_in_a_row_are_not_three_spaced_ones` | An edge is exactly a review, and FSRS damps a run of them |
| `a_miss_reviews_nothing_else_and_practice_does_not_teach` | Again goes nowhere, and an edge cannot teach |
| `nearer_the_target_is_reviewed_before_a_collapsed_topic` | Higher recall first |
| `the_authored_order_decides_between_topics_that_are_equally_ready` | A number breaks a tie and never beats a prerequisite |
| `the_same_log_always_picks_the_same_question` | Rotation is deterministic |
| `the_same_attempts_in_any_order_pick_the_same_topic` | Order in the file does not matter |
| `a_rating_is_one_of_four_and_reads_and_writes_as_a_number` | The log's rating is FSRS's number |
| `cycles_are_rejected` | In prerequisites and in practice |

Run:

```
cargo test -p anneal-core
```
