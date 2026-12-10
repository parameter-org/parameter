---
title: Checking a course
description: What parameter check does, and every error and warning it reports.
---

`parameter check` finds every problem in a course before a learner meets it. Run it in a course, or at the root of a workspace for every course in it. [The parameter command](/course/cli/) says how to install it.

```
parameter check
parameter check --quick
```

| Step | What it checks | Needs |
| --- | --- | --- |
| The folder and the headers | The manifest, the layout, every header, every link, and the graph. One pass in `parameter-course`, with no course code run. | nothing |
| Types | The components' types, when the course has a `tsconfig.json`. | TypeScript, installed in the course with `npm install` |
| The build | Every lesson and question compiled and every import linked, as the app does it. | Node |
| A render | Every lesson and question rendered once. | Node |

The first step has to pass for the build and the render to run, since a course that does not load cannot be built. `--quick` runs only the first two steps. A course with a `tsconfig.json` and no TypeScript is checked without its types, and a note says so.

The command exits 1 when any course has an error. Warnings are printed and do not fail the check.

The app runs the first step and the build when it opens a course, and lists what either found before the first lesson. An error stays on screen and the course does not open. A warning stays on screen and the course opens.

The pass keeps going after a problem, so one bad file does not hide the next.

## Errors from the pass

The app refuses a course with any of these.

The folder:

- `parameter.toml` missing, not TOML, or not the [manifest it should be](/course/layout/#parametertoml): a missing or unusable `name`, a blank `title`, another `format`, an unknown key, or a value it takes from a workspace that does not set it
- the source folder missing, or with no topic in it
- a `topic.mdx` or a `question.mdx` directly in the source folder, and not in a folder of its own
- a folder that holds a topic or a question, or a question, whose name is not [usable](/course/layout/#names)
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

## Errors from the types, the build, and the render

- a type error in a component, when the course has a `tsconfig.json`. The message names the file, the line, and the column. Only `parameter check` finds this: the app and `parameter build` remove types without checking them.
- MDX or a component that does not compile. The message names the file and the line.
- a JSON file that is not JSON, or a stylesheet with an `@import` or a `url()` to a course file
- a [link](/course/topics-and-questions/#what-a-body-can-hold) in a lesson or a prompt that does not lead to a web address
- a lesson or a question that cannot be loaded, that is not something that can be shown, or that throws when it is rendered. Only `parameter check` finds this ahead of time. In the app it shows on the card that uses it.

The build reaches every file any lesson can load, so a broken component is found when the course is opened and not when a learner reaches it. [Builder](/course/builder/) says how.
