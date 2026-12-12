---
title: Parameter
description: An open standard for courses, and the tools for writing them. Players read the same courses and keep the same records.
---

Parameter is an open standard for courses: a course is a folder of lessons and questions, written in an open format, checked like code, and shared like software. Any player can show it, and a learner's log, every answer they gave and every lesson they read, moves with them from one player to another.

This repository is the standard and its tools. Players are separate programs built on it. [Para](https://github.com/parameter-org/para) is one, a desktop app that schedules reviews so each topic comes back just before it would be forgotten.

| | |
| --- | --- |
| Specifications | [The course format](/spec/course-format/), [the Player API](/spec/player-api/), [the log](/spec/log/), and a [conformance suite](/spec/#conformance) |
| The command | `parameter`: `init`, `check`, `lock`, `list` |
| Rust crates | `parameter-course` reads and checks a course. `parameter-compiler` builds it into modules. `parameter-log` reads a learner's log and joins it to a course. `parameter-cli` is the command. |
| Other code | `packages/types`: `@parameter-org/types`, the Player API in TypeScript. |
| Example courses | `examples/intervals` and `examples/equations` |

## What is standard, and what is a player's

The standard is what has to be the same everywhere, so that a course written once works in any player and a learner's history is never trapped in one:

- **The course format:** the folder, the manifest, topics and questions, `requires`, what a check observes, the body's dialect, links, the lock file, and what is an error.
- **The log:** every answer a learner has given and every lesson they were shown, in every course, as a folder every player shares, and how a line joins a course as it is now.
- **The Player API:** the `parameter` module a component imports, and the `--parameter-*` variables a course may style with.

Everything else is a player's to choose: how it chooses the next question, its keys, its layout, and its settings. `requires` is a fact about content, so every player honours it, and what else it does with the graph is its own.

```
course folder ──▶ parameter-course ──▶ Course ──▶ a player ◀── parameter-log ◀── log
                  read, check            │
                                         └──▶ parameter-compiler ──▶ modules a page loads
```

The crates know nothing of a player. `parameter-course` does not depend on `parameter-compiler`, so a tool that only reads courses, such as a linter or an importer, does not compile a JavaScript compiler: `parameter-course` has 19 dependencies, and `parameter-compiler` brings about 140 more.

## Where to go

| You want to | Read |
| --- | --- |
| Write a course for the first time | [Your first course](/course/first-course/) |
| Create, check, or lock a course from the command line | [The parameter command](/course/cli/) |
| Know exactly what a course may contain, and what is an error | [The course format](/spec/course-format/) |
| Write a course that teaches well | [Writing a good course](/course/writing/) |
| Draw or ask something Markdown cannot | [Components and media](/course/components/) |
| Find out why a course will not open | [Checking a course](/course/checking/) |
| Know how a course becomes modules a page can load | [Builder](/course/builder/) |
| Read or write a learner's log | [The log](/spec/log/) |
| Write a player of your own | [The Player API](/spec/player-api/) |
| See what is not built | [Limits and what is next](/limits/) |
