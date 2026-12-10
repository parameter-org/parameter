---
title: Scheduling
description: How Parameter's own scheduler replays the log into memory, decides when a topic is learned and due, and chooses the next question, and the reason for each rule.
---

This page is the one statement of how Parameter's own scheduler works. Each rule is followed by its reason.

The scheduler is not part of the standard. The [specifications](/spec/) say what a course and a log are. This is one way to choose questions from them, using FSRS, and another study tool may choose by other rules. What any scheduler has to do is read the same courses and logs, and never teach a topic before the topics it [requires](/spec/course-format/#5-edges).

The scheduler is `crates/parameter-study/src/scheduler.rs`. It is a pure function of four inputs: the course graph, the attempt log, a clock, and a retention target. The same four give the same memory and the same next question. There is no random source.

## Two parts

**Memory is FSRS.** How a memory grows with a review, how it fades with time, and what a grade means are all [FSRS](https://github.com/open-spaced-repetition/fsrs-rs), through the `fsrs` crate with its default parameters. `parameter-study` has no formula of its own. A topic is one FSRS card, and an attempt is one FSRS review. A course reports a [result](/spec/course-format/#6-results-and-grading), not a grade, so this scheduler makes the grade: see [A result as a grade](#a-result-as-a-grade).

**The graph is ours.** FSRS schedules cards that have nothing to do with each other. A course is a graph, and three things come from that:

- when a topic counts as learned
- which topic may be taught next
- what an answer on a topic counts for the topics it [practises](/spec/course-format/#5-edges)

## What FSRS is given, and what it gives back

A review is a grade and the time since the last review of that card. FSRS has four grades: Again, a lapse, and Hard, Good, and Easy, a recall with less or more effort. FSRS keeps two numbers per card. Stability is how many days it takes for recall to fall to 90%. Difficulty runs from 1 to 10. From those and the time elapsed it gives the chance of recall now, and how many days until recall falls to any target.

| The scheduler asks | FSRS call |
| --- | --- |
| the memory after a review | `memory_state`, stepping one review from the current state |
| recall now | `current_retrievability` |
| days until recall reaches the target | `interval_at_retrievability` |

### A result as a grade

A course reports a result: a score from 0 to 1, whether it passed the question's pass mark, and perhaps how hard it felt. FSRS wants one of its four grades. This scheduler makes one, in `Grade::of`:

| The result | The grade |
| --- | --- |
| did not pass | Again |
| passed, and the effort was hard | Hard |
| passed, and the effort was easy | Easy |
| passed | Good |

*Why so.* FSRS treats Again as a lapse and the other three as recalls, and the grade changes how much the memory grows. Whether the answer passed is the author's judgment of whether the learner has the idea, so it decides lapse or recall. Effort is the one thing beyond that which FSRS's Hard and Easy stand for. The score beyond passing, the duration, and how easy a `choice` question was to guess are kept in the log and not used yet: they are on [Limits and what is next](/limits/).

The retention target is FSRS's desired retention. It is the person's, it lies in `0.5..=0.99`, and it changes when a topic is due and nothing about the memory. It is never written to the log. [Using the app](/study/using/#retention) says where it is set.

The parameters are FSRS's defaults. FSRS can fit them to a person from their review history, and the attempt log is that history in the form its optimizer reads. Fitting is [not done yet](/limits/).

## Replay

Sort the attempts as [Attempt log](/spec/attempt-log/#reading) describes, and walk them in that order. Three rules apply to each one.

### Every attempt is a review of its topic

The first attempt gives the topic a memory: a stability, in days, and a difficulty. Each later one updates that memory with the time since the last review and the grade. This is one step of the FSRS model, and FSRS decides everything about it, including how little a second review counts when it comes minutes after the first.

The attempts made while a topic is being learned are reviews like any other. By the time a topic is learned its memory already reflects them, including the misses.

### A topic is learned after three counted successes

While a topic is not learned, the scheduler keeps a list of counted successes for it, oldest first.

- A recall, which is a result that passed, adds the question to the list, unless that question is already on the list while another question of the topic is not. So a repeat of one question counts only after every question has a counted success.
- A result that did not pass removes the newest entry and leaves the rest.
- The attempt that brings the list to 3 (`PASSES`) makes the topic learned. It stays learned.

*Why.* FSRS gives a card a memory at its first review and has no notion of the card being taught. A course needs one, because a topic unlocks the topics that require it. Three comes from Rawson and Dunlosky (2011), who set an initial criterion of three correct recalls before spacing began. Counting misses comes from the work on mastery criteria: a count that ignores misses passes someone who answers at chance, and one that clears itself on every miss throws away real evidence when answers are noisy (Pelánek, 2018). Taking one back sits between the two.

### A recall is also a review of each topic the answer practises

The course format says only that answering a question exercises each topic in its topic's `practice` list and in the question's own, and leaves what that is worth to the study tool. This scheduler counts it as a review: when an attempt passed, each topic named in its topic's `practice` list or its question's, if that topic is learned, gets an FSRS review graded Good at the same moment.

*Why each part of that is so.*

- **It is a whole review, not a fraction of one.** An earlier version gave an edge a weight and scaled the review by it. FSRS has no scaled review, and the people who label prerequisites agree on whether an edge exists and stop agreeing when asked how strong it is. So an edge is yes or no.
- **It is an ordinary review, so FSRS handles the timing.** Three questions on a new topic, in one sitting, are three reviews of what it practices, seconds apart. FSRS gives very little for a review that follows another so closely.
- **It does not carry on.** If C practices B and B practices A, a recall on C reviews B and not A. A chain of edges would otherwise keep a foundation reviewed forever by work that is far from it.
- **A miss reviews nothing else.** A wrong answer on a later topic says little about an earlier one, and FSRS's only grade for a miss is Again, which is a strong claim to make about a topic that was not asked.
- **It cannot teach.** A topic that is not learned is not reviewed through an edge, so an edge cannot stand in for teaching a topic or unlock what requires it.

Math Academy's public account describes the same two graphs, with weighted edges and with misses flowing the other way. This is the same idea with the weights and the reverse flow removed, because FSRS has no place to put them.

## Recall, due, and depth

**Recall**, at any moment, is FSRS's retrievability for the topic's memory and the time since its last review.

**Due** means the topic is learned and recall has fallen to the target. The time until then is FSRS's interval for the target. Neither is stored.

**Depth** is `0` for a topic with no prerequisites. Otherwise it is one more than the deepest prerequisite. Depth uses `requires` only.

A prerequisite that has faded is still learned. It is due, and it does not lock anything.

## The next question

1. **Continue a started topic.** If any topic is not learned and has at least one attempt, continue it. The kind is teach, and the question is the teach question in step 5. Among several such topics, the largest attempt count wins. This hold lasts until the topic is learned, including across sessions, because it is replayed from the log. A due review of another topic waits.
2. **Otherwise collect candidates.** A learned topic that is due is a review. A topic that is not learned, whose every prerequisite is learned, is a teach.
3. **Set aside the topic just answered.** If the topic of the latest attempt is a candidate and another candidate exists, drop it. Latest means the maximum of `(at, position in the file)`. Step 1 does not do this.
4. **Sort the rest and take the first.** The order is:
   1. how many due topics a recall on the question it would ask would review, descending
   2. teach before review
   3. higher recall
   4. the order the author [numbered](/spec/course-format/#order) the topics in
   5. shallower depth
   6. topic name, ascending
5. **Choose the question.** A teach starts at `questions[attempts % count]` and takes the first question from there, wrapping around, that has no counted success. If every question has one, it asks `questions[attempts % count]`. A review asks `questions[reviews % count]`.

No candidate means there is nothing to teach and nothing due.

The lesson is shown on a teach when the topic has had no attempts yet. A review does not show it first.

The choice also carries `refreshes`: the due topics a recall on this question would review, which are the topic itself when it is due and each due topic the question practises, through its topic's list or its own. It is empty during step 1, where `continuing` is true.

*What that order does, on purpose.*

- A started topic is finished before anything else.
- A review that covers two due topics, itself and one it practices, comes before one that covers only itself. That is the saving a practice edge buys.
- At an equal count, a new topic comes before a review, so teaching is not starved by a backlog of single reviews.
- Among reviews, the one nearer the target comes first. A topic that has collapsed stays due and is reached in turn.
- The topic just answered is set aside once, so two topics are interleaved.

*What it takes from learning research.*

- **Retrieval, spaced.** Practice testing and distributed practice are the high-utility techniques in Dunlosky and colleagues (2013). The log holds only produced attempts.
- **Finish the new procedure, then switch.** Rohrer, Dedrick, and Stershic (2015) found interleaving beats blocking. The scheduler stays on a topic until it is learned and then leaves it.
- **Examples, then the attempt.** Sweller and Cooper (1985). The lesson is shown the first time a topic comes up, before its first question, and writes nothing.
- **Do not let new topics outrun review.** Reddy and colleagues (2016) describe a tipping point when new items arrive faster than reviews can be kept up. The count in step 4 is the brake. There is no cap on new topics in a session.

## What the scheduler cannot see

`crates/parameter-study/tests/graph_stress.rs` drives the scheduler from the outside and records three things it cannot check.

**Whether a topic's questions are equivalent.** `a_mixed_question_pool_can_master_a_skill_it_never_tested` answers three questions that test one thing, in a topic whose fourth question tests another, and the topic is learned. Authors have to make the questions of a topic equivalent.

**Whether the learner is the model.** `our_schedule_reviews_a_foreign_learner_late` runs a learner whose memory follows other rules. Across 240 reviews given when FSRS's defaults predicted recall of 0.898, the learner's own chance of recall averaged 0.735, and they recalled 75% of the time. Default parameters are an average over many people. Fitting them to one person's log is what closes that gap.

**Whether a `requires` edge is needed.** A gate that never shows a locked topic cannot be found wrong from the log. In `a_false_order_is_invisible_until_a_probe_bypasses_the_gate`, with a `requires` edge that was not needed, the later topic had no attempts before the earlier one was learned, and the run had 1 failure. Without the edge, it was taught first and failed 71 times in 80 attempts. A probe that shows a locked topic without teaching it would audit an edge. There is no such record.

## In the code

| What | Where |
| --- | --- |
| The graph and what it refuses | `Graph::new` in `scheduler.rs` |
| One-off replay | `progress` and `next_question` |
| A replay that is kept and added to | `Replay`, which a `Session` holds. It replays the log once, and `push` adds each new attempt, so a step costs the same with a hundred attempts in the log as with a hundred thousand. |
| The tests that hold each rule | The `tests` module of `scheduler.rs`. Each test is named for the rule it holds, such as `a_miss_takes_back_the_latest_counted_success`. |

Run them with `cargo test -p parameter-study`. A change to a rule on this page is a change to one of those tests.
