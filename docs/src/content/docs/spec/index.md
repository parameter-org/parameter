---
title: Specifications
description: The three specifications that make Parameter a standard - what they cover, how they are versioned, and the conformance suite that checks an implementation.
---

Parameter is a set of formats first and a set of programs second. Courses and learners' logs outlast any scheduler or app, so the formats are specified precisely and change slowly, and the programs are free to change.

| Specification | Version | Covers | Between |
| --- | --- | --- | --- |
| [Course format](/spec/course-format/) | 7 | The folder, `parameter.toml`, topics and questions, `requires`, the result each check gives an answer, links, and what is an error. | An author and every tool that reads a course |
| [Player API](/spec/player-api/) | 5 | What a player gives a course: the `parameter` module, React, how a body is shown and styled. A player loads a course from its source. | A course's components and every player |
| [Attempt log](/spec/attempt-log/) | 2 | The record of a learner's answers, how it is read, and how a line is joined to a course that has changed. | Every study tool |

## What is not specified

How a player chooses the next question is not part of the standard. [Para's scheduler](https://github.com/parameter-org/para/blob/main/docs/scheduling.md), which uses FSRS, is one way. Another tool may schedule by other rules, for mastery, for an exam, or by another memory model. It still reads the same courses, honours `requires`, and reads and writes the same log.

Nor is how a player looks, beyond the [styling it promises a course](/spec/player-api/#styling).

## Conformance

`conformance/` in this repository is a suite of cases that any implementation can run. Each is data, not code:

| Folder | A case is | An implementation passes when |
| --- | --- | --- |
| `conformance/course/valid/` | a course, and an `expected.json` of what it holds | it loads the course with no error, and finds the same topics, questions, order, and history |
| `conformance/course/invalid/` | a course with one mistake, and the file the error is in | it refuses the course, with an error in that file |
| `conformance/grading.json` | a check, an answer, and the result | it grades the answer the same way |
| `conformance/log/` | a course, an `attempts.jsonl`, and the attempts once read and joined | it reads and joins the log the same way |
| `conformance/render/` | a body, and the HTML it renders to, or the step at which it is an error | it compiles and renders the body to the same HTML, or refuses it at that step |

Each case says what it shows in its `case.json`. `conformance/README.md` gives the exact layout of a case.

`parameter-course`, `parameter-compiler`, and `parameter-log` run the suite in their tests, and the page's tests (`npm test`) run the rendering cases, since the reference compiler for bodies is JavaScript. A change to a specification comes with the cases that show it.

The suite does not yet cover components imported from a course's files, or the Player API, which needs a player to test.

## How a specification changes

Each specification has a version. A change that keeps every valid course, player, or log valid, such as a new optional field, stays in the same version. Any other change is a new version, and the course format says which Player API version its courses use. A tool says which versions it reads.
