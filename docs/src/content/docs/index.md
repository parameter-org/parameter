---
title: Anneal
description: A course folder, a private attempt log, and an app that replays both.
---

Anneal is a course folder plus a private log of attempts. A lesson and a question are MDX files, so a course can show and ask anything a component can draw, and each file starts with a small header of data that says where it sits in the graph and how it is graded. The app replays the log and asks the next question. It does not store a memory, a due date, or a completion flag.

The reference implementation is the Rust library `crates/anneal-core`. The desktop app in this repository is one program that follows it. Another could be written against the same pages.

## What to read

The [protocol](/protocol/) is the requirement. A course, a log, or an app conforms when it matches those pages.

The [builder](/design/builder/) explains how the app turns a course into what a learner sees.

The [scheduler](/design/scheduler/) explains what is FSRS and what the course graph adds to it. It is not a second set of requirements.

[Not in the protocol](/design/open/) lists decisions that are written down so they can be audited, and that the library does not implement.

## Repository

| Path | What it is |
| --- | --- |
| `crates/anneal-core` | The library: the scheduler, the one pass that reads and validates a course, the [builder](/design/builder/), and the `anneal-validate` command. |
| `src` and `src-tauri` | The desktop app. `src-tauri/src/protocol.rs` serves the open course to the page. `src/bindings` is written by `cargo test` from the Rust types the two halves exchange. |
| `types/anneal.d.ts` | The description of the `anneal` module a course imports. |
| `scripts/render-courses.tsx` | Builds and renders every lesson and question of a course, outside the app. |
| `examples` | Courses. `intervals` and `equations`. |
| `docs` | This site. |

Run the app from the repository root with `npm install` and `npm run tauri dev`. Run this site with `npm run docs`.
