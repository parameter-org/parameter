---
title: App
description: How an app loads a course, grades a try, and chooses the next question.
---

An app loads one course directory, reads [the graph](/protocol/graph/) and [the attempt log](/protocol/attempts/), and calls the scheduler with a clock and a retention target. The same four inputs produce the same memory and the same next question. There is no random source and no second model.

The course is read in [one pass](/protocol/graph/#validating-a-course). An app does not open a course for which that pass reports an error.

The desktop app does this through `current_step` and `submit_attempt`. Its clock is the system time in unix seconds, truncated toward zero. The JSON it exchanges with the app uses camelCase names. The log file does not.

When the desktop app opens a course, it first calls `validate_course`, which returns everything the pass found. An error stays on screen and the lesson does not start. A warning stays on screen and the lesson starts. The same lines are printed to the process stderr.

## Retention

The target is a probability in `0.5` through `0.99`, inclusive. The library default is `0.9`.

The target belongs to the person, not to a course. The app reads it from `$XDG_CONFIG_HOME/anneal/config.toml`, or `~/.config/anneal/config.toml` when `XDG_CONFIG_HOME` is unset. The file is TOML, and the only key is `retention`. A missing file leaves the default. A file that exists and is not that record, names an unknown key, or sets `retention` outside the range fails the course load. The target is an argument of the replay. It is never written into the log, and it does not change strength.

```toml
retention = 0.9
```

## Showing a lesson and a prompt

A lesson and a prompt are MDX bodies from the course. The app builds every one of them when it opens the course, as the [builder](/design/builder/) page describes. A course that opens has built completely, and showing a body during a session is importing a module that is already built.

A component that throws while it is shown is reported on its own card. The session goes on.

Course code is not sandboxed. It runs in the app, with what the app can do. The desktop app opens only the example courses in this repository. An app that opens a course from elsewhere has to ask the person whether they trust it first, and this one does not do that yet.

A criterion and an accepted answer are plain text from the question's header, and are shown as text.

## Grading

The app accepts a reply for the question the scheduler just returned. Any other question id is an error. The reply carries the question id, whether this is a reveal, optional text, an optional choice, and an optional score.

A reveal appends nothing. The outcome says nothing was logged and returns the question's criterion, as the documents section describes.

Otherwise:

- `exact` requires non-empty text. The app compares it with each accepted string and ignores any score on the reply. A match scores `1`. Anything else scores `-1`.
- `choice` requires a non-empty choice. The app compares it with the answer and ignores any score on the reply. A match scores `1`. Anything else scores `-1`.
- `self` is two steps. A reply with text and no score appends nothing and returns the criterion, so the person can see it. A later reply that carries a score appends that score. The score still has to be a legal attempt score.
- `custom` requires a score. The app does not look at text or choice. The score comes from a component in the prompt, which calls `submit(score)` from `useAttempt()`. The app takes a report only from the question that is on screen, and only once.

For `exact` and `choice`, comparison strips every whitespace character, maps to lowercase, maps `−`, `–`, and `—` to `-`, maps `×` to `*` and `÷` to `/`, and strips trailing `.`. An empty string does not match. If the strings still differ and the expected string contains `=`, the given string may match the part after the first `=`, when that part is non-empty. `self` and `page` do not use that comparison.

The desktop app shows a `self` criterion with three buttons: Met (`1`), Partly (`0.5`), and Missed (`-1`). Those three values are this app's buttons. Another app may return any legal score.

A reveal is not offered on a `custom` question. The component holds its own answer, so the app has nothing to show.

## Replay

Sort attempts as the log page describes. Walk them in that order.

While a topic has no memory, the app keeps a list of counted successes for it, oldest first. `score > 0` adds the question to the list, unless that question is already on the list while another question of the topic is not. A repeat of one question therefore counts only after every question has a counted success. A miss removes the newest entry and leaves the rest. The attempt that brings the list to 3 (`PASSES`) writes the first memory at that attempt's time. A topic with three or more questions is mastered on three different questions. The initial strength is `1 / -ln(0.9)`, so recall is `0.9` one day later. That `0.9` sizes the first gap. It is not the person's target. The mastering attempt does not grow that strength again.

A positive score, including one during teaching and one that was not counted, then walks practice edges toward earlier topics and updates each one that already has a memory. The credit applied along a path is the attempt score times the best path product. An earlier topic with no memory is left alone, so this credit cannot create a memory and cannot unlock its dependents. A negative score during teaching flows nowhere.

Once a topic has a memory, a later attempt updates that memory and sets `last` to the attempt time, on a pass and on a miss. The review count increments either way. A positive score then flows toward earlier topics. A negative score flows the other way, toward topics that practice the one that was missed, again by the best path product.

A practice credit is that fraction of a review. It updates strength with the credit as the score, and then moves `last` the same fraction of the way to the attempt time:

```
last = last + round(credit * (at - last))
```

A credit of `1` is the same as an explicit review. Recall is higher after the move, so a second credit a minute later grows strength much less than the first. Three questions on a new topic in one sitting are worth about one review of what it practices, not three.

A penalty updates strength and leaves `last` alone, so the topic comes due sooner. A non-finite credit or penalty, or one of `0`, is skipped. Both are clamped to `[-1, 1]` first.

```
elapsed_days = saturating_seconds(now - last) / 86400
recall       = clamp(exp(-elapsed_days / strength), 0, 1)

success: strength * (1 + score * (1 - recall) * 8)
failure: strength * (1 + score * (1 + (1 - recall)) * 0.45)
```

`8` is `GROWTH`. `0.45` is `LAPSE`. A success is `score > 0`. A non-finite result leaves strength unchanged. Otherwise strength is at least `0.25` days. The reference library computes strength and recall in 32-bit floats.

Due means the topic has a memory and `recall <= target`. Mastery means a memory exists. Neither is stored.

The public counts on a topic are the counted successes and the attempts from before the memory was written, including the attempt that wrote it. The successes can go down. Later reviews increment a separate review count, which is used only to rotate questions.

## The next question

1. If any topic has no memory and has at least one attempt, continue it. The kind is teach, `continuing` is true, and `refreshes` is empty. The question is the teach question in step 5. Among several such topics, the largest attempt count wins. Ties go to the later topic name. This hold lasts until the memory is written. A topic with no attempts yet is not in this hold.
2. Otherwise collect candidates. A topic with a memory and `recall <= target` is a review. A topic with no memory, whose every prerequisite has a memory, is a teach. A faded prerequisite still has a memory, so it does not lock a topic that was already taught, and it does not un-ready a topic that is waiting to be taught.
3. If the topic of the latest attempt is a candidate and another candidate exists, drop it. Latest means the maximum of `(at, file position)`. Step 1 does not do this.
4. Sort the rest by how many topics a full success would refresh, descending, then teach before review, then higher recall, then the order the author [numbered](/protocol/graph/#numbers-order-things-and-are-not-part-of-the-name) the topics in, then shallower depth, then topic name ascending. Take the first.
5. A teach starts at `questions[attempts % count]` and takes the first question from there, wrapping around, that has no counted success. If every question has one, it asks `questions[attempts % count]`. A review asks `questions[reviews % count]`.

`refreshes` lists the mastered topics whose recall is at or below the target and whose recall would be strictly above the target after this task. The chosen topic is included when it is itself due, because an explicit success sets `last` to now. Each earlier topic is included when a practice credit equal to the path weight would put its recall above the target. The list is sorted by id. It is empty during step 1.

No candidate means there is nothing to teach and nothing due. The desktop app shows that as an empty session.

The lesson is shown on a teach when the topic has had no attempts yet. The lesson writes nothing by itself. A review does not show it first.

## Labels

The app labels a topic for display. The label is not stored and it is not an input to the scheduler.

- `due` when it has a memory and recall is at or below the target
- `retained` when it has a memory and is not due
- `locked` when it has no memory, no attempts, and some prerequisite has no memory
- `new` when it has no attempts and every prerequisite has a memory
- `learning` when attempts have started and it has no memory yet

## Desktop boundary

The app asks the process for `current_step` and sends `submit_attempt`. The step includes the kind (`teach` or `review`), `continuing`, whether to show the lesson, the topic, the title, the lesson and the prompt as MDX source with the course path of the file each is in, the question path, the check, `refreshes`, the successes, and the attempts. The reply sends that same question path back.

The check the app receives is `exact`, `choice` with its choice strings, `self`, or `custom`. The answer key for `exact` and `choice` stays in the process until a reveal or a graded outcome.

A course is opened once, with `open_example`, and it is then held in memory: its files read, its graph built, and its log replayed from. Every command after that works on the open course, and no command takes a folder from the page. The course folder is not read again for a step or an answer.

To build, the page asks for `course_mdx`, compiles what it gets, and sends it back with `course_build`. After that every file of the course is at an address on the `course` scheme, as the [builder](/design/builder/) page describes.

The outcome says whether a line was written, the score if one was, whether an `exact` or `choice` answer was correct, and the criterion text when there is one.
