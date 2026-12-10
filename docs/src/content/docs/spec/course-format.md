---
title: Course format 6
description: The specification of a course - its folder, its manifest, its topics and questions, the one edge between topics, what a question observes about an answer, and what is an error.
---

This is the specification of a Parameter course, format 6. A course that follows it can be read by any tool that reads format 6, and graded the same way by any player. The guides, [Your first course](/course/first-course/) and the pages beside it, teach the same things by example. Where they differ, this page is right.

What a course's components can import from a player is [Player API 3](/spec/player-api/). What a learner's answers leave behind is [Attempt log 2](/spec/attempt-log/). The [conformance suite](/spec/#conformance) checks an implementation against all three.

## 1. A course

A course is a folder that holds `parameter.toml` and a folder named `src`. Every path in a course is relative to the course folder and uses `/`.

```
parameter.toml          the manifest
src/                    the course itself
  01-foundations/       a group
    02-equality/        a topic
      topic.mdx
      01-what-stays/    a question
        question.mdx
```

A course is only source. A tool that reads a course writes nothing into `src/`.

## 2. The manifest

`parameter.toml` is TOML with one table, `[course]`. Anything else in it is an error.

```toml
[course]
name = "someone/equations"
title = "Linear equations"
format = 6
```

| Key | Required | Value |
| --- | --- | --- |
| `name` | yes | `course` or `owner/course`, each part a [name part](#names). The name identifies the course wherever its folder is. |
| `title` | yes | A string that is not blank. |
| `format` | yes | The integer `6`. A tool refuses a format it does not read. |
| `description` | no | A string. |
| `authors` | no | A list of strings. |
| `license` | no | A string, ideally an SPDX licence identifier. |
| `repository` | no | A string. |

An unknown key is an error, and so is a value of the wrong type. The **short name** is the part of `name` after the `/`, or the whole name when there is none.

## 3. Topics and questions

Every folder in `src/` is one of three things:

| A folder that holds | Is |
| --- | --- |
| `topic.mdx` | a **topic** |
| `question.mdx`, and is below a topic | a **question** of that topic |
| neither | a **group**, which only contributes its name to the names below it |

A folder whose name starts with `_` is a **draft**: no topic or question is looked for in it. Its files can still be linked to. A file or folder whose name starts with `.` is never read. Every other file and folder is the course's to arrange, and is read only when something links to it (section 7).

These are errors:

- a topic inside another topic
- a question or a topic inside a question
- a `question.mdx` that is not below a topic, or that is in the same folder as a `topic.mdx`
- a `topic.mdx` or a `question.mdx` directly in `src/`
- a missing `src/`, or a `src/` with no topic
- a topic with no question

### Names

A **name part** is one or more lowercase ASCII letters, digits, and `-`, not starting or ending with `-`.

A folder may start with an **order number**: digits and a `-`. The number orders the folder and is not part of its name, so `02-equality` is named `equality`. A folder whose name is only digits, such as `10`, keeps them as its name and is also numbered by them.

- A **topic's name** is the names of the folders from `src/` down to the topic, joined with `/`: `foundations/equality`.
- A **question's name** is its topic's name, `/`, and the names of the folders from the topic down to the question: `foundations/equality/harder/two-moves`.

A folder that holds a topic or a question, or is on the way to one, must have a name that is a name part, or it is an error. Any other folder may be named anything. Two topics with one name, or two questions of one topic with one name, are an error.

A name is a path, so renaming or moving a topic's folder makes it a new topic, and renaming a question's makes it a new question.

### Order

Topics are in the order of their paths: folder by folder, a numbered folder before one with no number, numbers compared as numbers, and then names. A topic's questions are in order by the same rule. A topic's **order** is the list of numbers on its path, outermost first, and is empty when no folder on the path has one.

## 4. The two files

`topic.mdx` and `question.mdx` are each a **header** and a **body**. When the first line of the file is `+++`, the header is the TOML between it and the next line that is `+++`, and the body is everything after. Otherwise the header is empty and the whole file is the body. A header that is opened and never closed is an error.

The body is MDX, with the Markdown of GitHub: tables, struck-through text, task lists, footnotes, and autolinks. Section 7 says what it may link to.

### Topic header

```toml
title = "One-step equations"
requires = ["foundations/equality", "foundations/integers"]
```

| Key | Value |
| --- | --- |
| `title` | A string. When it is missing or blank, the title is the topic's name. |
| `requires` | A list of topic names. No name twice. Section 5. |

Both keys are optional. An unknown key is an error. The body is the topic's **lesson**. An empty lesson is a warning.

### Question header

```toml
[check]
kind = "custom"
pass = 0.6
```

The header is required, and holds exactly one table, `[check]`: a `kind`, the fields of that kind, and optionally `pass`. A field that belongs to another kind, or an unknown key anywhere in the header, is an error. The body is the question's **prompt**, and is required.

| `kind` | Fields |
| --- | --- |
| `exact` | `accept`: a non-empty list of strings. A string listed twice is a warning. |
| `choice` | `choices`: two or more strings, none repeated. `answer`: one of the choices. |
| `self` | `criterion`: a non-empty string. |
| `custom` | none. The prompt must import or define a component, or it is an error. |

`pass` is the [pass mark](#6-results-and-grading): a number above 0 and at most 1. When it is missing it is 1, full marks. Any other value is an error.

## 5. Requires

`requires` is the one edge between topics. It says this topic builds on those: a learner needs them first. A study tool does not teach a topic before every topic it requires.

A name in `requires` must be a topic of the course, and not the topic itself, or it is an error. The `requires` edges may not form a cycle.

What else a study tool does with the graph, such as reviewing a topic less because later topics build on it, is the tool's own.

## 6. Results and grading

Every answer to a question ends in a **result**: what the question observed, and nothing about what it means for memory. What a study tool does with a result is its own.

| Field | Is |
| --- | --- |
| `score` | A number from 0 to 1: how much of the answer was right. A check that can only tell right from wrong gives 0 or 1. |
| `passed` | Whether `score` reached the question's pass mark, `pass`. The author decides how good is good enough, in the question's header. |
| `response` | Optional. What the learner gave, as text: the typed answer, the choice, or what a component says they did. For the record. |
| `effort` | Optional. `hard` or `easy`: how hard the answer felt, when the learner or a component says so. |

The player that shows the question may add how long the answer took. That is in [Attempt log 2](/spec/attempt-log/#an-attempt), not in the result, since a question does not see the clock.

Each kind of check gives its score this way:

| `kind` | The learner gives | `score` | `response` |
| --- | --- | --- | --- |
| `exact` | non-empty text | 1 when it [matches](#61-matching) any string in `accept`, 0 otherwise | the text |
| `choice` | one of the choices | 1 when it matches `answer`, 0 otherwise | the choice |
| `self` | text, then, after seeing the criterion, a judgment of how much of it the answer meets: not at all, partly, or fully | 0, 0.5, or 1 | the text |
| `custom` | whatever the component asks | what the component reports, through [Player API 3](/spec/player-api/#the-parameter-module) | what the component reports |

A score sent with an `exact` or `choice` answer is ignored: the check works it out. A score outside 0 to 1 is not a result, and is refused.

A player may show the accepted answer, the right choice, or the criterion without the learner answering. That is not an answer and has no result.

### 6.1 Matching

A given string matches an expected one when they are equal after each is changed by these steps, in order:

1. Remove every whitespace character.
2. Make every letter lowercase.
3. Replace `−` (U+2212), `–` (U+2013), and `—` (U+2014) with `-`, `×` with `*`, and `÷` with `/`.
4. Remove `.` characters from the end.

An empty given string matches nothing. When the two still differ and the expected string contains `=`, the given string also matches when it equals the changed part of the expected string after its first `=`, if that part is not empty. Nothing else is done: `0.5` does not match `1/2`.

## 7. Links

A body or a component links to other files of the course. A link is written in one of three forms:

| Form | Leads to |
| --- | --- |
| `./name`, `../name`, or a bare relative path in a Markdown image | the path relative to the folder of the file it is written in |
| `@course/name` | the path relative to `src/` |
| `parameter`, `react`, `react/jsx-runtime` | the modules a player provides ([Player API 3](/spec/player-api/#what-a-player-provides)) |

A link that leaves the course folder, or enters a folder whose name starts with `.`, is an error. An import of anything else, such as a package name, is an error.

A path leads to the file at that path. When there is none and the path has no extension, it leads to the first of `.tsx`, `.ts`, `.jsx`, `.js` that exists. A link to a file that does not exist is an error.

### What can be linked

| File | Linked by | Gives |
| --- | --- | --- |
| A component: `.tsx`, `.ts`, `.jsx`, `.js` | `import` or `import("…")` with a plain string | Its exports. A component's own imports follow the same rules. |
| A snippet: any `.mdx` file that is not a topic's or a question's | `import`, with the extension written | A component that shows it. |
| An image | a Markdown image, `![description](path)`, or `import` | In an image, the picture. Imported, its address. A Markdown image with no description is a warning. |
| A sound or a video | `import` | Its address. |
| A stylesheet: `.css` | `import "./file.css"` | Its rules, put on the page once. It may not `@import` or use `url()` to name a course file. |
| Data: `.json` | `import` | Its value. |

Media is any file whose type is `image/*`, `audio/*`, or `video/*`. A sound or a video in a Markdown image is an error. A `src="…"` attribute with a plain path in a body is an error: a file a body uses is imported, or shown as a Markdown image.

A Markdown link in a body leads to the web: an address that starts with `http://`, `https://`, `mailto:`, or `tel:`, or a place on the same page, `#name`. A link to anything else is an error. A body never sends a learner to another lesson, because what is shown next is the player's to decide.

## 8. Errors and warnings

A course with an **error** is not a course: a tool refuses to load it. A **warning** is something the author probably did not mean, and the course still loads.

The errors and warnings are every "is an error" and "is a warning" on this page, and these, which only building or rendering the course can find:

- a body or a component that does not compile
- a body that, built, is not a component, or throws when it is rendered with nothing answered

A checker reports each problem with the file it is in. It does not stop at the first.

## Versions

This is format 6. A change that makes a valid format 6 course invalid, or that changes how one is graded or named, is a new format number. A course says its format in `format`, and a tool says which formats it reads.

| Format | Changed |
| --- | --- |
| 6 | Simpler. No `practice` edges, no `aliases`, no workspaces, and the source folder is always `src/`. A name part is lowercase letters, digits, and `-`, and an order number is digits and `-`. |
| 5 | An answer ends in a result, a score and whether it passed a pass mark, in place of format 4's four grades. |
