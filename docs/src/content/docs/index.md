---
title: Parameter
description: Two systems. One describes and builds a course. The other studies it, and spaces the reviews.
---

Parameter teaches from a course folder. It shows a lesson, asks a question, and brings each topic back just before it would be forgotten.

It is two systems, kept apart on purpose.

| | Courses | Studying |
| --- | --- | --- |
| What it is about | The content: topics, lessons, questions, and what counts as a right answer | A learner working through that content over weeks |
| What it reads | A course folder | A loaded course, and the learner's attempt log |
| What it writes | Nothing. A course folder is only source. | One line in the log for each rated answer |
| Specification | [Course format 5](/spec/course-format/), [Player API 2](/spec/player-api/) | [Attempt log 2](/spec/attempt-log/) |
| Rust crates | `parameter-course` reads and checks a course. `parameter-compiler` turns it into modules. `parameter-cli` is the command. | `parameter-study` |
| Other code | `packages/course`: the MDX setup, the course check, and `parameter.d.ts` | The desktop app: `src-tauri` and `src` |
| Command | `parameter`: `new`, `check`, `build`, `list` | `npm run tauri dev` |

## The one thing between them

The course side loads a folder, its `parameter.toml` and its `src/`, into a `Course`: its topics and their edges, each question and its check, and where every lesson and prompt is. The study side takes that `Course`, a log, a clock, and a retention target. It never opens a course file.

```
course folder ──▶ parameter-course ──▶ Course ──▶ parameter-study ◀── attempt log
                  read, check                     replay, choose, grade, append
                        │
                        └──▶ parameter-compiler ──▶ modules a page loads
```

Nothing goes the other way. `parameter-course` does not depend on `parameter-study` or on FSRS, so Rust refuses any study code that leaks into it. It does not depend on `parameter-compiler` either, so a tool that only reads courses, such as a linter or an importer, does not compile a JavaScript compiler: `parameter-course` has 19 dependencies, and `parameter-compiler` brings about 140 more. A course can be written, checked, and built without anything knowing that a learner exists.

Two things are defined by the course side and used by the study side:

- **What a check observes.** How a typed answer is compared, the score each kind of check gives, and the pass mark are part of writing a question, so they are in [the course format](/spec/course-format/#6-results-and-grading). A question reports a result, a score and whether it passed, and says nothing about memory.
- **The `parameter` module** a component imports: `useAttempt`, whose `submit` takes a result, and `useKeys`. A course is written against it, and the app provides it, the way a site builder's theme provides its API.

## Where to go

**Writing a course**

| You want to | Read |
| --- | --- |
| Write a course for the first time | [Your first course](/course/first-course/) |
| Create, check, or build a course from the command line | [The parameter command](/course/cli/) |
| Keep several courses in one repository | [Several courses in one repository](/course/workspaces/) |
| Know exactly what a course may contain, and what is an error | [Course format 5](/spec/course-format/) |
| Write a course that teaches well | [Writing a good course](/course/writing/) |
| Draw or ask something Markdown cannot | [Components and media](/course/components/) |
| Find out why a course will not open | [Checking a course](/course/checking/) |
| Know how a course becomes modules a page can load, and what `dist/` holds | [Builder](/course/builder/) |

**Studying**

| You want to | Read |
| --- | --- |
| Study with the app, move your progress, or change how often it reviews | [Using the app](/study/using/) |
| Know why a question was chosen | [Scheduling](/study/scheduling/) |
| Read or write the log | [Attempt log 2](/spec/attempt-log/) |
| Write a player of your own | [Player API 2](/spec/player-api/) |
| Work on the app itself | [App](/study/app/) |

**Both**: what is not built is on [Limits and what is next](/limits/).

## Specifications

The formats are the standard, and the programs here are one implementation of them. [Course format 5](/spec/course-format/), [Player API 2](/spec/player-api/), and [Attempt log 2](/spec/attempt-log/) are specified and versioned, and a [conformance suite](/spec/#conformance) checks an implementation against them. How the next question is chosen is not: Parameter's [scheduler](/study/scheduling/) is one way, and a second study tool may choose its own, as long as it reads the same courses and logs and honours `requires`.
