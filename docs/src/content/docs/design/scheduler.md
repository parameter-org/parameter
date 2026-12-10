---
title: Scheduler
description: Why the scheduler chooses the question it does. This page is design, not a second protocol.
---

This page explains the scheduler. The requirements are the [course layout](/protocol/graph/), the [attempt log](/protocol/attempts/), and the [app](/protocol/app/). Where this page and those pages disagree, those pages are the ones `crates/anneal-core` implements.

The scheduler that chooses the next question is a pure function in `crates/anneal-core/src/scheduler.rs`. Same graph, same attempt log, same clock, same retention target: same question. There is no random source and no second model.

The desktop app calls that function. It opens one course directory and shows the question `next_question` returns. `current_step` asks `next_question`. `submit_attempt` appends one attempt when the attempt counts. The lesson is shown on the first meeting with a topic, and it does not schedule.

## Records

Authored, and rejected at load if they are inconsistent:

```rust
TopicSpec { id, requires, questions }
PracticeSpec { topic, earlier, fraction }
```

A topic is one claim a single performance can judge. Its questions are equivalent probes of that claim. Lessons and questions hang off the topic. They are not vertices. A step inside an explanation is a page in the lesson. If two performances can come apart, they are two topics.

`requires` is the set of topic names that must already have a memory before this topic may be taught. Several incoming edges are AND. It is a boolean partial order. It carries no credit. A missing practice edge is zero and is not inferred from `requires`.

`Practice { topic, earlier, fraction }` is a separate weighted edge. Practicing `topic` counts as `fraction` of one review of `earlier`. The scheduler takes any `fraction` in `(0, 1]`. A course file can only say `"all"`, `"most"`, or `"some"`, which are 1, 0.75, and 0.25. People who label prerequisites agree on whether an edge exists and stop agreeing when asked how strong it is, so three levels are as much as a hand-written weight can carry. The edge is a topic-level average: if only some questions inside `topic` drill `earlier`, split the topic. Multi-hop credit is the product of the fractions along a path, and the best path is kept. Success sends credit down the practice edges. Failure sends a penalty up the reverse edges.

Learned, append-only:

```rust
Attempt { at: u64, question: String, score: f32 }
```

`at` is unix seconds. `score` is in `[-1, 1]` and is never 0. The sign is the question's own criterion. The absolute value is evidence strength. The log is the source of truth. Memory is a cache of the log and is not stored.

The app writes the log at `.anneal/attempts.jsonl`, one JSON object per line, with the field names `at`, `question`, and `score`. A trailing partial line is dropped. The directory is gitignored. The course repo is the graph, the lessons, and the question records. Progress never enters that repo.

Derived by `progress`:

```rust
Memory { strength: f32, last: u64 }   // strength is in days
TopicView { id, successes, attempts, mastered, memory, recall, due, depth }
```

`recall` is computed at `now`. Mastery means a memory exists. A memory is written when the topic's counted successes reach `PASSES` (3). A miss takes the newest one back. It does not clear the rest.

`next_question` returns:

```rust
Next {
    task: Task { topic, question, kind }, // kind is Teach or Review
    refreshes: Vec<String>, // mastered ids a full success would lift above the target
    continuing: bool,        // an already-started topic is being finished
}
```

`None` means nothing is legal to teach and nothing is due. `refreshes` is empty while `continuing` is true.

## Course files

The scheduler never reads the folder. `validate.rs` reads it in one pass and `course.rs` turns the result into a `Graph`. The layout, the records, and what makes a course invalid are on the [course layout](/protocol/graph/) page, and are not repeated here.

Two properties of that layout matter to the scheduler. A topic is one directory, so the graph node, its lesson, and its probes move together. A question's identity is its path, `topic/stem`, so a logged line names its topic even after the question file is gone.

The scheduler never reads a check or its parameters. The app grades `exact` and `choice`, `self` returns a score after the person has seen the criterion, and a `custom` question's own component reports the score. How each is graded is on the [app](/protocol/app/) page.

On the equations course the practice levels are in the topic records:

- `equality` requires `integers` and does not practice it.
- `one-step` requires `equality` and `integers`. It practices `equality` at `most` and `integers` at `some`.
- `two-step` requires `one-step` and `like-terms`. It practices `one-step` at `most`. The problems arrive pre-combined, so `like-terms` has no practice edge.
- `both-sides` requires `two-step` and `equality`. It practices `two-step` at `most`. `equality` is required and not drilled.

## Replay

`progress` and `next_question` both replay the log.

1. Sort attempts by `(at, input index)`. Equal timestamps keep the order they were given. After that sort, a later `at` than `now`, an unknown question, a non-finite score, or a score outside `[-1, 1]` is an error. A score with absolute value below `1e-6` is treated as zero and rejected. Shuffling a log of distinct timestamps does not change the result. `the_same_attempts_in_any_order_pick_the_same_topic` locks that. The "times go backwards" check is unreachable after this sort.
2. While a topic has no memory, replay keeps a list of its counted successes. `score > 0` adds the question, unless that question is already on the list while another question of the topic is not. A miss removes the newest entry. `a_miss_takes_back_the_latest_counted_success` and `repeating_one_question_does_not_master_a_topic_with_others` lock both halves.
3. The attempt that brings the list to 3 writes the first memory at that timestamp. Initial strength is sized so recall is 0.9 after one day:

   `strength = FIRST_GAP_DAYS / -ln(0.9)` with `FIRST_GAP_DAYS = 1`

   That 0.9 is only the sizing point. It is not the person's target. The mastering success does not then grow this strength again.
4. A positive score, including one during teaching, walks the practice graph downward and credits earlier topics that already have a memory. An earlier topic with no memory is left untouched, so a credit cannot master it and cannot unlock its dependents. A negative score during teaching flows nowhere.
5. Once a topic has a memory, a later attempt on any of its questions is a review. The explicit update changes strength and sets `last` to the attempt time, on a pass and on a miss. The review counter increments either way and rotates the next question. A positive score then flows down the practice graph. A negative score flows up the reverse edges.

A practice credit is a fraction of a review, and it is applied as one. Strength is updated with the credit as the score. Then `last` moves that fraction of the way to the attempt time. A credit of 1 is an explicit review.

The clock has to move for the update rule to work. Growth is scaled by `1 - recall`, which is what makes an early review worth little. A credit that left `last` alone left recall alone too, so every credit was paid at the full overdue rate. Teaching a dependent with three questions in a minute, over a 0.8 edge, took a day-old prerequisite from 9.5 to 28.0 days of strength. Three explicit reviews of that prerequisite in the same minute gave 17.1. With the clock moving, the same three questions give 17.1. `three_quick_credits_are_worth_no_more_than_three_quick_reviews` locks that.

A penalty flowing up changes strength and leaves `last`. Moving the clock forward would raise recall and hide the topic that just lost strength.

The retention target is an argument of `progress` and `next_question`. It must lie in `0.5..=0.99`. It changes which topics are due. It does not change strength. The app reads it from the person's own config file, described on the [app](/protocol/app/#retention) page. The scheduler does not read that file.

## Recall and the strength update

```
elapsed_days = saturating_seconds(now - last) / 86400
recall       = exp(-elapsed_days / strength)
```

Recall is clamped to `[0, 1]`. Due means mastered and `recall <= target`.

The update is a pinned curve in `scheduler.rs`. It is not FSRS, and it is not Math Academy's FIRe. The shape is the part that carries the learning rule: a success while recall is still high grows strength less, and a failure while recall is already low shrinks it more.

```
success: strength * (1 + score * (1 - recall) * GROWTH)     // GROWTH = 8
failure: strength * (1 + score * (1 + (1 - recall)) * LAPSE) // LAPSE = 0.45
```

Non-finite results leave strength unchanged. Otherwise the floor is `MIN_STRENGTH_DAYS = 0.25`.

At the default target 0.9, with score `±1`:

| Situation | Factor applied to strength |
| --- | --- |
| Success at recall 0.99 (just practiced) | 1.08 |
| Success at recall 0.90 (on time for the default target) | 1.80 |
| Success at recall 0.50 | 5.00 |
| Failure at recall 0.90 | 0.505 |
| Failure at recall 0.00 | 0.10, then the 0.25-day floor if that is larger |

Because the first strength is sized for recall 0.9 at one day, the first review is due one day after mastery only when the target is 0.9. A higher target comes due sooner. A target of 0.8 comes due at `ln(0.8) / ln(0.9)` days, about 2.1 days. The test `first_review_is_due_a_day_after_mastery_and_not_before` uses target 0.9: not due an hour after mastery, due a day and a minute after.

An explicit review sets `last` even when the score is negative, so recall at that instant is 1 and the topic leaves the due set. The smaller strength brings it back to the target sooner. At the floor, the wait until recall 0.9 is about 38 minutes.

## How `next_question` picks

1. If any unmastered topic has `attempts > 0`, continue that topic. The kind is `Teach`, `continuing` is true, and `refreshes` is empty. The question is the teach question in step 5. Among several open topics, the largest attempt count wins. Ties go to the later topic name, because the scan keeps a count that is greater or equal and the map is ordered by id. This hold lasts until the memory is written, including after the app is closed, because it is replayed from the log. A due review of another topic waits. The very first attempt of a topic is not a hold. `an_unfinished_topic_is_continued_ahead_of_a_due_review` locks the hold.
2. Otherwise collect candidates. A mastered topic with `recall <= target` is a review. An unmastered topic whose every prerequisite has a memory is a teach. Everything else is absent. A faded prerequisite does not remove a memory, so it does not relock a mastered dependent, and it does not un-ready a topic that is waiting to be taught. When both are candidates, the due prerequisite still outranks a brand-new dependent, because the review refreshes itself and the new topic refreshes nothing unless a practice edge says otherwise. The faded-prerequisite test also interleaves off the prerequisite, which is why that call teaches the dependent.
3. If the topic of the chronologically last attempt is a candidate and another candidate exists, drop it. Chronological means the maximum of `(at, input index)`, not the last slice element. The hold in step 1 is exempt, so a topic in progress is repeated on purpose.
4. Score each survivor by how many mastered topics a full success would lift above the target. Sort by that count descending, then `Teach` before `Review`, then higher recall, then the order the author numbered the topics in, then shallower depth, then topic name. Take the first.
5. A teach starts at `questions[attempts % len]` and takes the first question from there, wrapping, that has no counted success, so a correct answer always counts. If every question has one, it asks `questions[attempts % len]`. A review asks `questions[reviews % len]`. Both rotations count passes and misses. No RNG.

`refreshes` includes the chosen topic when it is itself due, because an explicit success sets `last` to now and recall returns to 1. It also includes each mastered earlier topic down the practice closure whose practice credit, equal to the path weight, would put recall above the target. A weight too small to do that does not count. The list is sorted.

Consequences of that order, kept on purpose:

- A review that retires two due topics beats a new topic that retires one. `practice_lets_one_task_retire_due_prerequisites` and `practice_weight_is_the_best_product_along_the_path` lock direct edges and a two-hop product (`0.5 * 0.5`).
- At an equal refresh count, `Teach` sorts ahead of `Review`, so a new topic that would lift one due topic beats a review that refreshes only itself. A new topic with no practice edges has an empty refresh list, so it loses to every due review that is still in the set.
- Among due reviews with the same refresh count, the one nearer the target wins, ahead of the one whose recall has collapsed. `nearer_the_target_is_reviewed_before_a_collapsed_item` locks that. The collapsed item is not abandoned. It remains due and its next failure shrinks strength faster.
- Interleaving can skip a review that would refresh more topics when that review was the topic of the last attempt.
- An open topic is continued ahead of due reviews of other topics for the rest of its initial successes.
- After the third success, the next call leaves that topic if anything else is legal. `stays_on_a_stage_until_three_successes_then_changes_topic` locks the block and the switch. The test name still says stage. The behavior is the topic.

Replay will accept a log that masters a dependent before its prerequisite. `requires` is a gate on future teaching, not a check that rewrites history.

The app labels each topic for display: due, retained, locked, new, or learning. The labels are defined on the [app](/protocol/app/#labels) page. They are not stored and are not an input to `next_question`.

## What the rules are taking from learning research

The policy is the operational reading of these findings. The coefficients `GROWTH`, `LAPSE`, and the 0.25-day floor are not estimates from the papers, and they are not published FIRe or FSRS constants.

**Retrieval, delayed.** Practice testing and distributed practice are the high-utility techniques in Dunlosky, Rawson, Marsh, Nathan, and Willingham (2013). Roediger and Karpicke (2006) found about 61% recall a week later after repeated testing, against about 40% after repeated study. The log records a produced attempt. A row exists only after the attempt.

**Space by the forgetting curve.** Cepeda, Vul, Rohrer, Wixted, and Pashler (2008) found the useful gap grows with the retention interval and shrinks as a fraction of it. Reviewing when recall has fallen to the person's target widens the gap as strength grows. Lindsey, Shroyer, Pashler, and Mozer (2014) found a per-item memory trace beat a generic schedule. The memory here is that per-item state. The target is the person. It is not baked into the strength update.

**Three correct, then the curve.** Rawson and Dunlosky (2011) set an initial criterion of three correct recalls, then further relearning to one correct on widely spaced sessions. A fourth relearning added little. The scheduler stores the three as `PASSES`. A count that ignored misses would pass someone who answers at chance: on a four-way choice, twelve guesses reach three hits on average. Clearing the count on every miss throws away real evidence when answers are noisy (Pelánek, 2018). Taking one back sits between the two. It does not store a quota of later relearnings. Each later session is one review, and the curve decides when it is due. Successive relearning is the same mechanism on a longer horizon (Rawson, Dunlosky, and Sciartelli, 2013).

**Finish the new procedure, then switch topics.** Rohrer, Dedrick, and Stershic (2015) and the 2020 classroom replication found interleaving beats blocking, with the later test around d = 0.8, and the classroom study kept consecutive problems on different strategies. The scheduler leaves a topic once its three successes are in, provided another candidate exists. Inside a topic that has already been started, it stays until the memory is written. Due work waits. A miss takes back one counted success, so the hold can run longer than three questions.

**Do not let new items outrun review, and do not drain the backlog before teaching.** Reddy, Labutov, Banerjee, and Joachims (2016) describe a phase transition when new items arrive faster than reviews can be maintained. The refresh count is the brake: a review that clears more due topics wins. The backlog is not emptied first. A one-item review loses a tie to a new topic, and interleaving can set aside the previous topic even when it is due. The hold can then defer that review until the open topic reaches three successes. There is no separate cap on new topics per session. The phase transition is only partly honored.

**Mastery is a memory, not today's recall.** Mastery-learning programs in the Kulik, Kulik, and Bangert-Drowns (1990) meta-analysis sit near d = 0.5. Bloom's two-sigma figure is tutoring plus mastery plus other changes. Here a topic is mastered when a memory has been written. A later dip in recall makes it due. It does not lock dependents that were already mastered, and it does not take the memory away.

**Examples, then the attempt.** Sweller and Cooper (1985) found a worked example followed by a similar problem beat unguided solving for novices, and the advantage reverses once the person is no longer a novice. The lesson is that scaffold. The app shows it on the first meeting, before the question, and the lesson writes nothing by itself. Reviews show the question. Fragments inside the lesson stay unscored. Each logged question has to be a full probe of the topic.

**Partial credit is a magnitude.** Wang and Heffernan (2013) found continuous credit beat a binary knowledge-tracing observation. `score` is that continuous observation. Koedinger, Carvalho, Liu, and McLaughlin (2023) found a roughly constant learning rate per attempt, with prior knowledge doing the varying. The scheduler does not hardcode a number of attempts to mastery beyond the three successes. Prior knowledge is the memory a person already has, including implicit credit from later work.

**One task can maintain several mastered skills.** The practice edge is the compression the prerequisite graph does not provide. The equations weights above are that authored judgment.

**Feedback after the attempt.** Classroom quizzes favor feedback immediately after the try (Kulik and Kulik, 1988). The scheduler's contribution is the row contract: no attempt, no update. Grading stays with the question.

Response time is not evidence. There is no learning-styles record (Pashler, McDaniel, Rohrer, and Bjork). Sequencing with prerequisites is NP-hard, so the core scores the legal candidates and takes the unique maximum. It does not search for an optimal order.

## Where this is thinner than the systems it was checked against

Math Academy's public account, from Justin Skycak, separates a forward prerequisite graph from a backward practice graph whose weights are the fraction of the earlier topic a later topic exercises. Many prerequisites have weight 0. Credit flows down and penalties flow up. Their student model keeps a repetition count and a decaying memory, and those two receive different deltas. Early repetitions are discounted. Overdue failures move backward faster. FIRe, their implicit-review pass, runs in the review phase. A diagnostic treats a hit as evidence for a topic and its prerequisites, and a miss as evidence against a topic and its postrequisites. They also keep a mastery floor so a far downstream topic cannot be the only thing maintaining a foundation.

The scheduler keeps the two graphs, the signed magnitude, downward credit, upward penalty, and the rule that a due topic stays a candidate and refreshes at least itself. It is thinner in these ways:

- One strength and one explicit clock, not a repetition count plus a separate memory value. The attempt log can feed a richer update later. The scheduler does not need to change to do that.
- A positive score during teaching does flow down to earlier topics that already have a memory. Published FIRe is review-phase only. Skycak's account discounts a repetition that arrives early and does not say whether an implicit one moves the review clock. Here it does, by the weight. Implicit credit still cannot create a memory. `a_successful_lesson_strengthens_a_mastered_skill_and_a_miss_does_not` locks both the downward success and the refusal to flow a teaching miss upward.
- There is no diagnostic propagation beyond authored practice edges. A correct answer is not evidence for a prerequisite unless a practice edge says so. A miss is not evidence against a postrequisite unless the reverse walk says so.
- There is no mastery floor. A chain of `all` edges can be the only maintenance a foundation gets, because a full credit is a full review. Over-large weights have the opposite failure: one advanced task retires an earlier topic it barely drills. The fraction is an authored average and the graph accepts an honest 0 by omitting the edge.
- There is no confusable-topic edge. Near-lookalike separation is only "do not repeat the topic you just did."
- The raw attempt is not stored. `score` already assumes a scorer. A later scorer cannot be replayed from the log.
- Knowledge-space models (Doignon and Falmagne, and ALEKS in that tradition) make each fine skill its own atom. That is a good outer fringe and a bad review compressor. The memory atom is the topic. Questions are probes, not nodes. VanLehn's outer loop is `next_question`. The inner loop is the question.

## What the stress tests can and cannot see

`crates/anneal-core/tests/graph_stress.rs` drives `next_question` and `progress` from the outside.

Equivalent probes are not enforced. `a_mixed_question_pool_can_master_a_skill_it_never_tested` logs `q0`, `q1`, and `q2` on a four-question topic, leaves the held-out latent at the 0.12 guess rate, and still reports recall above 0.95. Authors have to make the probes equivalent. The scheduler cannot check.

`our_schedule_reviews_a_foreign_learner_late` runs a learner whose success multiplies strength by 1.55 and whose failure multiplies it by 0.6, with a locked skill near 12%. Across 20 seeds it administered 240 reviews at a mean predicted recall of 0.900. The learner's own mean probability at those reviews was 0.497, and the hit rate was 0.529. The gap is the frozen constants, not the graph. Fitting the constants on the same reviews would make the test gameable.

A gate that never presents a locked topic is unfalsifiable from the attempt log, because every logged line updates a memory. `a_false_order_is_invisible_until_a_probe_bypasses_the_gate` (seed `0x6100`) records that directly. With the `requires` edge, `a_late` had 0 attempts before `z_early` had a memory and the run had 1 failure. The flat graph taught `a_late` first and recorded 80 late attempts and 71 failures. A measurement probe that scores without writing a memory would audit the edge. It is not part of the log, and it is not a record in this crate.

Graph adjacency plus append-only replay is order-independent. A chain of 600 topics and 1,800 attempts took 516 ms in a debug build for one `progress` plus one `next_question` on 2026-11-30. The test fails the run above 1.5 seconds. The cost is quadratic because each event rewalks a long practice chain. Shallow practice edges stay cheap. A matrix does not help because the graph is sparse. A rebuildable memory checkpoint is a later fix.

## Public API

Exported from `anneal_core`:

```rust
pub const PASSES: u32 = 3;

pub fn progress(graph: &Graph, attempts: &[Attempt], now: u64, target: f32)
    -> Result<Progress, Error>;

pub fn next_question(graph: &Graph, attempts: &[Attempt], now: u64, target: f32)
    -> Result<Option<Next>, Error>;
```

Also exported: `Graph`, `TopicSpec`, `PracticeSpec`, `Attempt`, `Memory`, `TopicView`, `Progress`, `Kind`, `Task`, and `Next`. The crate root also exports `retention_target`, `validate` with `Report`, `Diagnostic`, and `Severity`, and the app functions `snapshot`, `current_step`, and `submit_attempt`, plus the types those use. `FIRST_GAP_DAYS` is public on the `scheduler` module and is not re-exported at the crate root. `GROWTH`, `LAPSE`, and `MIN_STRENGTH_DAYS` are private constants in `scheduler.rs`.

```rust
let graph = Graph::new(
    vec![TopicSpec {
        id: "equality".into(),
        requires: vec!["integers".into()],
        questions: vec!["equality/01".into(), "equality/02".into()],
    }],
    vec![PracticeSpec {
        topic: "one-step".into(),
        earlier: "equality".into(),
        fraction: 0.75,
    }],
)?;
let next = next_question(&graph, &log, now, 0.9)?;
```

## Tests that lock the policy

Scheduler tests in `scheduler.rs`:

| Test | Rule |
| --- | --- |
| `stays_on_a_stage_until_three_successes_then_changes_topic` | Three successes, then another legal topic |
| `prerequisite_blocks_the_later_topic` | `requires` is an AND gate, including a diamond |
| `a_single_success_does_not_master` | One hit writes no memory |
| `first_review_is_due_a_day_after_mastery_and_not_before` | First gap at target 0.9 |
| `an_early_review_grows_strength_less_than_an_on_time_review` | High recall grows less |
| `practice_lets_one_task_retire_due_prerequisites` | One review can refresh itself and two due topics |
| `nearer_the_target_is_reviewed_before_a_collapsed_item` | Equal refresh count, higher recall wins |
| `failing_a_mastered_skill_weakens_what_claims_to_practice_it` | A miss flows up a practice edge |
| `three_different_questions_master_the_topic` | Any of the topic's questions count toward the three |
| `cycles_are_rejected` | Prerequisite cycles and practice cycles |
| `the_same_log_always_picks_the_same_question` | Rotation is deterministic |
| `the_same_attempts_in_any_order_pick_the_same_topic` | Sort order, not slice order, picks the previous topic |
| `a_zero_score_is_rejected` | Zero is not an observation |
| `a_faded_prerequisite_still_leaves_the_next_topic_legal` | A due prerequisite does not relock |
| `practice_weight_is_the_best_product_along_the_path` | Two-hop weight is the product |
| `implicit_practice_does_not_create_mastery` | No memory, no implicit update |
| `a_successful_lesson_strengthens_a_mastered_skill_and_a_miss_does_not` | Teaching credit flows down only when positive. A full credit sets `last` |
| `a_practice_credit_moves_the_clock_by_its_fraction` | A 0.25 credit moves `last` a quarter of the way |
| `three_quick_credits_are_worth_no_more_than_three_quick_reviews` | Massed credit is damped like massed review |
| `a_miss_takes_back_the_latest_counted_success` | A miss removes one counted success |
| `repeating_one_question_does_not_master_a_topic_with_others` | Three counted successes cover three questions |
| `an_unfinished_topic_is_continued_ahead_of_a_due_review` | An open topic blocks a due review |
| `the_retention_target_does_not_change_strength` | Target is a due threshold |
| `a_topic_without_questions_is_rejected` | A topic needs at least one question |
| `a_duplicate_question_is_rejected` | Question ids are unique across the graph |
| `the_authored_order_decides_between_topics_that_are_equally_ready` | A numbered folder breaks a tie, and never beats a prerequisite |

App tests in `course.rs` lock the app contract: a reveal writes nothing, a client-supplied score does not override `exact` or `choice`, three successes move `next_question` to the next topic, a `self` answer shows the criterion before it logs, a trailing partial log line is dropped, and `examples/equations` loads with its practice edges.

Run:

```
cargo test -p anneal-core
cargo check -p anneal
```
