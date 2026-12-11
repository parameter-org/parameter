---
title: Changelog
description: What each version of Parameter changed - the course format, the Player API, the attempt log, and the tools - and how to move a course to it.
---

Parameter has [one version](/spec/#versions) for the standard and its tools. Each release is a tag, `v<version>`, on the [repository](https://github.com/parameter-org/parameter).

## Unreleased

- `parameter check` no longer renders lessons and questions, and needs no Node. It runs no course code, so checking a course you did not write is safe. `--quick`, which skipped the steps that needed Node, is gone.
- A component used in a body and neither imported nor defined is an error found when the course is built. It was found only when the body was rendered.
- The rendering cases are now compile cases, `conformance/compile/`: whether each body compiles, with no expected HTML. What a body renders to is defined by MDX 3 and GitHub's Markdown.

## 0.1.0

The first release. It holds the [course format](/spec/course-format/), the [Player API](/spec/player-api/), the [attempt log](/spec/attempt-log/), the `parameter` command, the Rust crates, and `@parameter-org/types`.

A course says `parameter = "0.1"` in `parameter.toml`. Before this release, drafts of the specifications had numbers of their own, and a course said `format = 7`. To move such a course, replace that line with `parameter = "0.1"`; nothing else changed.
