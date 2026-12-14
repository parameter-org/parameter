---
title: Changelog
description: What each version of Parameter changed - the course format, the player specification, the log, and the tools - and how to move a course to it.
---

Parameter has [one version](/spec/#versions) for the standard and its tools. Each release is a tag, `v<version>`, on the [repository](https://github.com/parameter-org/parameter). While Parameter is in development, changes go into 0.1.0, and its release is cut again.

## 0.1.0

The first release, in development. It holds the [course format](/spec/course/), the [player specification](/spec/player/), the [log](/spec/log/), the `parameter` command, the Rust crates, and `@parameter-org/types`, under the MIT and Apache 2.0 licences. The [log](/spec/log/) is one per person, a folder of JSONL files every player shares, of answers and the lessons that were shown: each player session writes a file of its own, and readers merge them. The specifications are Course, Player, and Log, and a component answers the question it is in with `useQuestion()`: `answer(result)`, and `answered`. The `parameter` command is all Rust and runs no course code. A Markdown image of a course file is an import of the file. A question is answered in its body, with one of the question elements it imports from `parameter`, `<Choice>` with its `<Option>`s or `<Input answer="…" />`, or by a component of the course's own, and its header holds only `pass`. A typed answer is matched with its case folded, so `STRASSE` matches `straße`. The conformance suite has course, grading, log, compile, and build cases, and a course that checks a player against the player specification.

A course says `parameter = "0.1"` in `parameter.toml`. Before this release, drafts of the specifications had numbers of their own, and a course said `format = 7`. To move such a course, replace that line with `parameter = "0.1"`. A question whose header has a `kind` moves its answer into the body: `exact` with `accept` becomes `<Input answer={[…]} />`, `choice` becomes a `<Choice>` with an `<Option>` for each choice and `correct` on the answer, `custom` is dropped from the header, and `self`, which has no element, is asked another way.
