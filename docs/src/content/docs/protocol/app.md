---
title: App
description: How an app loads a course, grades a try, and chooses the next question.
---

An app loads one course directory, reads [the graph](/protocol/graph/) and [the attempt log](/protocol/attempts/), and calls the scheduler with a clock and a retention target. The same four inputs produce the same memory and the same next question. There is no random source and no second model.

The course is read in [one pass](/protocol/graph/#validating-a-course). An app does not open a course for which that pass reports an error.

The desktop app does this through `current_step` and `submit_attempt`. Its clock is the system time in unix seconds, truncated toward zero. The JSON it exchanges with the app uses camelCase names. The log file does not.

Opening a course in the desktop app returns everything the pass found. An error stays on screen and the lesson does not start. A warning stays on screen and the lesson starts. The same lines are printed to the process stderr.

## Retention

The target is a probability in `0.5` through `0.99`, inclusive. The desktop app's default is `0.9`.

The target belongs to the person, not to a course. The app reads it from `config.toml` in its config folder, the one the operating system gives each app. The library takes the target as an argument and reads no file. The file is TOML, and the only key is `retention`. A missing file leaves the default. A file that exists and is not that record, names an unknown key, or sets `retention` outside the range fails the course load. The target is an argument of the replay. It is never written into the log, and it does not change memory.

```toml
retention = 0.9
```

## Showing a lesson and a prompt

A lesson and a prompt are MDX bodies from the course. The app builds every one of them when it opens the course, as the [builder](/design/builder/) page describes. A course that opens has built completely, and showing a body during a session is importing a module that is already built.

A component that throws while it is shown is reported on its own card. The session goes on.

Course code is not sandboxed. It runs in the app, with what the app can do. The desktop app opens the courses that ship with it and any folder the person chooses. An app that opens a course from elsewhere should ask the person whether they trust it first, and this one does not do that yet.

A criterion and an accepted answer are plain text from the question's header, and are shown as text.

## Grading

Every answer ends as one of the four [FSRS ratings](/protocol/attempts/#a-line): Again, Hard, Good, or Easy.

The app accepts a reply for the question the scheduler just returned. Any other question is an error. The reply carries the question path, whether this is a reveal, optional text, an optional choice, and an optional rating.

A reveal appends nothing. The outcome says nothing was logged and returns the answer or the criterion.

Otherwise:

- `exact` requires non-empty text. The app compares it with each accepted string and ignores any rating on the reply. A match is Good. Anything else is Again.
- `choice` requires a choice. The app compares it with the answer and ignores any rating on the reply. A match is Good. Anything else is Again.
- `self` is two steps. A reply with text and no rating appends nothing and returns the criterion, so the person can see it. A later reply that carries a rating appends it. The desktop app shows the four ratings as four buttons, on the keys 1 through 4.
- `custom` requires a rating. It comes from a component in the prompt, which calls `submit(rating)` from `useAttempt()`. The app takes a report only from the question that is on screen, and only once.

The app can tell a right answer from a wrong one and nothing finer, so the checks it grades itself give only Good and Again. Hard and Easy come from the person, or from a component that knows more.

For `exact` and `choice`, comparison strips every whitespace character, maps to lowercase, maps `−`, `–`, and `—` to `-`, maps `×` to `*` and `÷` to `/`, and strips trailing `.`. An empty string does not match. If the strings still differ and the expected string contains `=`, the given string may match the part after the first `=`, when that part is non-empty.

A reveal is not offered on a `custom` question. The component holds its own answer, so the app has nothing to show.

## Replay

The memory model is [FSRS](https://github.com/open-spaced-repetition/fsrs-rs), with its default parameters. A topic is one FSRS card. The library does not have a formula of its own for how memory grows or fades.

Sort attempts as the log page describes. Walk them in that order.

**Every attempt is an FSRS review of its topic.** The first one gives the topic a memory: a stability, in days, and a difficulty. Each later one updates that memory with the time since the last review and the rating. This is one step of the FSRS library's model, and the library decides everything about it, including how little a second review counts when it comes minutes after the first.

**A topic is learned after three counted successes.** While a topic is not learned, the app keeps a list of counted successes for it, oldest first. A recall, which is any rating but Again, adds the question to the list, unless that question is already on the list while another question of the topic is not. A repeat of one question therefore counts only after every question has a counted success. Again removes the newest entry and leaves the rest. The attempt that brings the list to 3 (`PASSES`) makes the topic learned. This rule is not part of FSRS. It decides when a topic stops being taught and when the topics that require it may start.

**A recall is also a review of each topic it practices.** When an attempt is a recall, each earlier topic named in the topic's `practice` list, if it is learned, gets an FSRS review rated Good at the same moment. It is an ordinary review. Nothing is scaled. The edge is the author saying that answering here means doing that, so it counts as doing that. Only the topics named are reviewed: an edge does not carry on through another edge. Again reviews nothing else.

Recall, at any moment, is FSRS's retrievability for the topic's memory and the time since its last review.

Due means the topic is learned and recall has fallen to the target. The time until then is FSRS's interval for the target. Neither is stored.

## The next question

1. If any topic is not learned and has at least one attempt, continue it. The kind is teach, `continuing` is true, and `refreshes` is empty. The question is the teach question in step 5. Among several such topics, the largest attempt count wins. This hold lasts until the topic is learned. A topic with no attempts yet is not in this hold.
2. Otherwise collect candidates. A learned topic that is due is a review. A topic that is not learned, whose every prerequisite is learned, is a teach. A prerequisite that has faded is still learned, so it does not lock a topic that was already taught.
3. If the topic of the latest attempt is a candidate and another candidate exists, drop it. Latest means the maximum of `(at, file position)`. Step 1 does not do this.
4. Sort the rest by how many due topics a recall would review, descending, then teach before review, then higher recall, then the order the author [numbered](/protocol/graph/#numbers-order-things-and-are-not-part-of-the-name) the topics in, then shallower depth, then topic name ascending. Take the first.
5. A teach starts at `questions[attempts % count]` and takes the first question from there, wrapping around, that has no counted success. If every question has one, it asks `questions[attempts % count]`. A review asks `questions[reviews % count]`.

`refreshes` lists the due topics a recall on this task would review: the topic itself when it is due, and each due topic it practices. It is empty during step 1.

No candidate means there is nothing to teach and nothing due. The desktop app shows that as an empty session.

The lesson is shown on a teach when the topic has had no attempts yet. A review does not show it first. The person can open it from the question.

## The session screen

The session is a column of cards that scrolls like any page: a lesson, then its question, then the verdict, and the next piece below. A lesson that is taller than the window is scrolled. Moving on brings the next card to the top.

The app keeps few keys for itself. Enter moves on from a lesson or a verdict, and checks a typed answer. A digit picks a choice or a rating. The platform key with L opens the lesson above a question. Arrow keys, Space, and the trackpad scroll, as they do on any page.

A component in a lesson or a question is part of the page. It gets the pointer and the trackpad on its own elements with nothing in between. For the keyboard it calls `useKeys`, and gets each key press before the app's shortcuts while its card is the current one. Returning true takes the key. Typing in a text field is never passed on.

## Labels

The app labels a topic for display. The label is not stored and it is not an input to the scheduler.

- `due` when it is learned and recall is at or below the target
- `retained` when it is learned and not due
- `locked` when it has no attempts and some prerequisite is not learned
- `new` when it has no attempts and every prerequisite is learned
- `learning` when attempts have started and it is not learned yet

## Desktop boundary

The app asks the process for `current_step` and sends `submit_attempt`. The step includes the kind (`teach` or `review`), whether the topic has a lesson and whether to show it first, the topic, the title, the course paths of the lesson's file and the prompt's file, the question path, the check, `refreshes`, the successes, the attempts, and how many successes a topic needs. The page loads the lesson and the prompt by their paths, so no source is sent. The reply sends that same question path back.

The check the app receives is `exact`, `choice` with its choice strings, `self`, or `custom`. The answer key for `exact` and `choice` stays in the process until a reveal or a graded outcome.

A course is opened once and then held in memory: its files read, its graph built, and its log replayed from. `open_example` opens a course that ships with the app, `open_course` opens a folder the person chose, and `reopen_course` opens the one that was open last. Every command after that works on the open course. The course folder is not read again for a step or an answer, and the log is not replayed again: each new attempt is added to the replay the course already holds.

The page shows one course for as long as it lives. Choosing another course opens it and reloads the page, so no module of the course before it is still loaded.

The types of everything that crosses this boundary are written once, in Rust. `cargo test` writes the matching TypeScript into `src/bindings`.

To build, the page asks for `course_mdx`, compiles what it gets, and sends it back with `course_build`. After that every file of the course is at an address on the `course` scheme, as the [builder](/design/builder/) page describes.

The outcome says whether a line was written, the rating if one was, whether an `exact` or `choice` answer was correct, and the criterion text when there is one.
