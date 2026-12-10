---
title: App
description: What the desktop app does - loading a course, studying it, the commands between the page and the process - and how long each takes.
---

This page is for someone working on the app. [Using the app](/study/using/) is the page for someone studying with it.

The app is where the two systems meet. It loads a course with `parameter-course`, builds it with `parameter-compiler`, and studies it with `parameter-study`. It is two halves of its own. The **process** is Rust, in `src-tauri`. It holds the open course. The **page** is React, in `src`. It shows cards and compiles MDX. They talk through the commands below.

```
course folder ──▶ parameter-course ──┐
                  load and check,     │
                  parameter-compiler  ├─▶ process (src-tauri) ◀── commands, course:// ──▶ page (src)
attempt log ───▶ parameter-study ────┘   holds the open course                           shows cards,
                  replay, choose, grade                                                   compiles MDX
```

## Opening a course

`open_example` opens a course that ships with the app, `open_course` opens a folder the person chose, and `reopen_course` opens the one that was open last.

1. `Course::load`, from the course side, reads the folder in [one pass](/course/checking/) and returns everything it found. With an error, the course does not open. The same lines are printed to the process's stderr.
2. `Session::open`, from the study side, takes that course, the [retention target](/study/using/#retention), and the course's [log](/spec/attempt-log/), and replays the log once.
3. The page asks for the MDX with `course_mdx`, compiles it, and sends it back with `course_build`. `parameter-compiler` links and builds the rest, as [Builder](/course/builder/) describes. A file that does not build is an error like any other.

After that the course is held in memory: its files read, its graph built, its log replayed, and every module built. The course folder is not read again for a step or an answer, and the log is not replayed again.

The page shows one course for as long as it lives. Choosing another course opens it and reloads the page, so no module of the course before it is still loaded.

Neither crate chooses where the log is or what the target is. Both are arguments. The process chooses both, in `src-tauri/src/settings.rs` and `commands.rs`.

## A step

`current_step` asks the [scheduler](/study/scheduling/#the-next-question) for the next question, with the system time in unix seconds as the clock. The step holds:

- the kind, `teach` or `review`
- the topic, its title, and whether it has a lesson and whether to show it first
- the course paths of the lesson's file and the prompt's file. The page loads both by path, so no source is sent.
- the question path
- the check: `exact`, `choice` with its choice strings, `self`, or `custom`. The answer key for `exact` and `choice` stays in the process until a reveal or a graded answer.
- `refreshes`, the successes so far, the attempts so far, and how many successes a topic needs

## Grading

`submit_attempt` takes a reply for the question the scheduler just returned. A reply for any other question is an error. The reply carries the question path, whether this is a reveal, optional text, an optional choice, an optional score, response, and effort, and how many seconds have passed since the question became the current card.

A reveal appends nothing. Its outcome says nothing was logged and returns the answer or the criterion. The page does not offer a reveal on a `custom` question, where the component holds its own answer.

Otherwise the question's own check grades the reply, with `Check::grade` from `parameter-course`, against the question's pass mark. What each kind of check gives is the course format's: [Results and grading](/spec/course-format/#6-results-and-grading). What is the app's own is how a reply arrives:

- `exact` and `choice` replies carry the text or the choice. A score sent with them is ignored.
- `self` is two replies. The first carries the learner's text and no score, appends nothing, and returns the criterion so the learner can see it. The second carries the learner's judgment as a score: 0 for missed it, 0.5 for partly, 1 for got it.
- `custom` replies carry the score, response, and effort the component submitted. The page sends only the first report from the question on screen.

The page never asks the learner how hard an answer felt, so effort comes only from a component.

A graded reply appends one line to the log, as [Attempt log 2](/spec/attempt-log/) describes, flushes it to disk, and adds the attempt to the replay the session holds. The outcome sent back to the page says whether a line was written, the score and whether it passed, whether an `exact` or `choice` answer was correct, and the criterion text when there is one.

## The commands

| Command | Does |
| --- | --- |
| `list_examples` | The courses that ship with the app. |
| `open_example`, `open_course`, `reopen_course` | Open a course, as above. Each returns what the pass found. |
| `close_course` | Forgets the open course. |
| `course_snapshot` | The course's title and a [label](/study/using/#topic-labels) for each topic. |
| `course_mdx`, `course_build` | The two halves of the build. |
| `current_step`, `submit_attempt` | A step and a reply. |
| `register_app_modules` | Tells the process which modules the page provides to a course. |
| `smoke_enabled`, `smoke_report` | The self-check below: whether to run it, and what it saw. They do anything only in a development build started by `npm run check:app`. |

The types of everything that crosses this boundary are written once, in Rust. `cargo test` writes the matching TypeScript into `src/bindings`. The JSON uses camelCase names. The log file does not.

Course files reach the page over the `course://` scheme, and not through a command. [Builder](/course/builder/#serving) describes it.

## The session screen

The page is a column of cards in `src/Session.tsx`. The keys it keeps for itself are listed on [Using the app](/study/using/#keys).

A link never moves the window away from the app. `src/links.ts` catches every click on one, whether Markdown or a component drew it, and opens a web address in the browser.

A component in a lesson or a question is part of the page. It gets the pointer and the trackpad on its own elements with nothing in between. For the keyboard it calls `useKeys`, and gets each key press before the app's shortcuts while its card is the current one. A key with Cmd or Ctrl held, and typing in a text field, are never passed on.

## How long things take

`cargo run --release -p parameter-study --example bench` writes courses and logs of several sizes and times the parts a learner waits on. On 2026-12-02, on an Apple M-series laptop:

| Topics | Attempts | Open the course | Build components | Next step | Answer and next step |
| --- | --- | --- | --- | --- | --- |
| 50 | 1,000 | 6 ms | 1 ms | 0.05 ms | 6 ms |
| 500 | 10,000 | 58 ms | 11 ms | 0.5 ms | 19 ms |
| 500 | 100,000 | 99 ms | 11 ms | 0.5 ms | 28 ms |
| 2,000 | 100,000 | 304 ms | 46 ms | 2 ms | 22 ms |

Opening is reading every file of the course, then one replay. An answer is almost all the write to disk: the line is flushed before the answer counts, and that time varies from run to run.

The table leaves out compiling MDX, which the page does. `npm run check:app` prints how long the real window took to reach the first card. For the Intervals example in a development build that is about 80 ms.

## Checking the app

`npm run check:app` starts the real app with no course open, chooses the example course, goes from the first lesson to the first question, answers it, and moves on. It also checks that a course's stylesheet reaches the page and that a link to a file does not move the window. Then it exits with what it saw and how long the first card took. It is the check that the chooser, the page, the course scheme, and the session work together. It keeps its progress in a temporary folder, and it is only in a development build. The script is `src/smoke.ts`.
