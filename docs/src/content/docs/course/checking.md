---
title: Checking a course
description: The two commands that check a course, and every error and warning they report.
---

There are two checks, because there are two kinds of content. Both take one or more course folders, print `ok:` for a clean course, and exit 1 on any error.

```
parameter check examples/equations
npm run check:courses -- examples/equations
```

## Getting the `parameter` command

`parameter` is built from the `parameter-cli` crate. Install it from the root of this repository, once:

```
cargo install --path crates/parameter-cli
```

That puts `parameter` in `~/.cargo/bin`, which `rustup` adds to the `PATH`. Install it again after pulling changes. Without installing, the same command runs from the root of the repository as `cargo run -p parameter-cli -- check <course>`.

`npm run check:courses` runs from the root of this repository, after `npm install`. It builds the command itself, so it does not need `parameter` installed.

## The two checks

| Command | What it checks | How |
| --- | --- | --- |
| `parameter check` | The folder, the headers, the links, and the graph | One pass in `parameter-course`. It runs no course code. |
| `check:courses` | The bodies and the components | Checks the components' types, runs the build the app runs, then renders each lesson and question once. |

The app runs the pass and the build when it opens a course. It lists what either found before the first lesson. An error stays on screen and the course does not open. A warning stays on screen and the course opens.

The pass keeps going after a problem, so one bad file does not hide the next.

## Errors from the pass

The app refuses a course with any of these.

The folder:

- `course.toml` missing, not the [record it should be](/course/layout/#coursetoml), another format, or with an `id` that is not usable
- `topics/` missing, or with no topic in it
- a `topic.mdx` or a `question.mdx` directly in `topics/`, and not in a folder of its own
- a folder or a question whose name is not [usable](/course/layout/#names)
- a topic with no question
- a topic inside a topic
- a question or a topic inside a question
- a question that is not inside a topic, or that is in the topic's own folder
- two folders that come to the same topic name, or to the same question name

A header:

- a header that is not the record on [Topics and questions](/course/topics-and-questions/), or that is opened and never closed
- a question with no header or no prompt
- a repeated choice
- a `custom` question with no component
- an alias that clashes with a topic or with another alias

A link:

- a link to a file that is not there, or that leaves the course
- a sound or a video in Markdown's image syntax, or a tag with a plain path in `src`. Both are [imported](/course/components/#sound-and-video) instead.
- an import of anything but a file of the course, `parameter`, or `react`. The build also refuses a file that is not a component, an `.mdx` file, media, a stylesheet, or JSON.

The graph:

- a prerequisite or a practiced topic that does not exist, or that is the topic itself
- the same topic named twice in one list
- a cycle in the prerequisites, or in the practice edges

## Warnings from the pass

The app accepts these, and the author probably did not mean them.

- a topic with no lesson
- a practice edge to a topic that is not a direct or indirect prerequisite
- an image with no description
- a repeated string in `accept`

## Errors from the build

- a type error in a component, when the course has a `tsconfig.json`. Only `check:courses` finds this. The app removes types without checking them.
- MDX or a component that does not compile. The message names the file and the line.
- a JSON file that is not JSON, or a stylesheet with an `@import` or a `url()` to a course file
- a [link](/course/topics-and-questions/#what-a-body-can-hold) in a lesson or a prompt that does not lead to a web address
- a component that throws when it is rendered. Only `check:courses` finds this ahead of time. In the app it shows on the card that uses it.

The build reaches every file any lesson can load, so a broken component is found when the course is opened and not when a learner reaches it. [Builder](/course/builder/) says how.
