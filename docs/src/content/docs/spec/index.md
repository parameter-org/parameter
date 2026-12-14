---
title: Specifications
description: The three specifications that make Parameter a standard - what they cover, the one version they share, and the conformance suite that checks an implementation.
---

Parameter is a set of formats first and a set of programs second. Courses and learners' logs outlast any scheduler or app, so the formats are specified precisely and change slowly, and the programs are free to change.

| Specification | Covers | Between |
| --- | --- | --- |
| [Course](/spec/course/) | The folder, `parameter.toml`, topics and questions, `requires`, the result each check gives an answer, links, and what is an error. | An author and every tool that reads a course |
| [Player](/spec/player/) | What a player gives a course: the `parameter` module, React, how a body is shown and styled. A player loads a course from its source. | A course's components and every player |
| [Log](/spec/log/) | Every answer a learner has given and every lesson they were shown, in every course, shared by every player: where it is, how it is written and merged, and how a line is joined to a course that has changed. | Every player |

## What is not specified

How a player chooses the next question is not part of the standard. [Para's scheduler](https://github.com/parameter-org/para/blob/main/docs/scheduling.md), which uses FSRS, is one way. Another tool may schedule by other rules, for mastery, for an exam, or by another memory model. It still reads the same courses, honours `requires`, and reads and writes the same log.

Nor is how a player looks, beyond the [styling it promises a course](/spec/player/#styling).

## Conformance

`conformance/` in this repository is a suite of cases that any implementation can run. Each is data, not code:

| Folder | A case is | An implementation passes when |
| --- | --- | --- |
| `conformance/course/valid/` | a course, and an `expected.json` of what it holds | it loads the course with no error, and finds the same topics, questions, order, and history |
| `conformance/course/invalid/` | a course with one mistake, and the file the error is in | it refuses the course, with an error in that file |
| `conformance/grading.json` | a check, an answer, and the result | it grades the answer the same way |
| `conformance/log/` | a course, a log folder, and the course's answers and lessons once read, merged, and joined | it reads, merges, and joins the log the same way, and skips the same lines |
| `conformance/compile/` | a body, and whether it compiles | it compiles the body, or refuses it, as the case says |
| `conformance/build/` | a course whose components import other files, and where it fails, if it does | it builds the course, every import followed, or reports an error in that file |

Each case says what it shows in its `case.json`. `conformance/README.md` gives the exact layout of a case.

`parameter-course`, `parameter-compiler`, and `parameter-log` run the suite in their tests, and `parameter-compiler` runs the compile and build cases. A change to a specification comes with the cases that show it.

A player can only be tested by running it, so its cases are a course, `conformance/player/`: open it in the player, and every check on every card says whether the player passed. [The player specification](/spec/player/#conformance) says how.

## Versions

Parameter has one version, for the standard and for its tools together: the course format, the player specification, the log, the `parameter` command, the Rust crates, and `@parameter-org/types` are all released as one, with one tag, such as `v0.1.0`. This is Parameter 0.1.

A course says which version it is written for in `parameter.toml`, as a major and a minor version: `parameter = "0.1"`. That is the oldest version that reads it, as `go 1.22` is in a Go module. A tool reads a course for its own major version and its own minor version or an older one.

| A release that | Changes the | Example |
| --- | --- | --- |
| fixes a tool and changes no specification | patch: 0.1.0 to 0.1.1 | a better message from `parameter check` |
| adds to a specification, and leaves every valid course, player, and log valid | minor: 0.1 to 0.2 | a new question element, a new export in the `parameter` module, an optional field in the log |
| changes or removes something | major: 1 to 2 | renaming a header field, or moving to a new major version of React |

Before 1.0, a minor version may also change or remove something, because the standard is still settling. The [changelog](/spec/changelog/) says what each version changed, and how to move a course to it.

A change to a specification comes with the cases that show it.
