---
title: Course format 5
description: The specification of a course - its folder, its manifest, its topics and questions, their edges, what a question observes about an answer, and what is an error.
---

This is the specification of a Parameter course, format 5. A course that follows it can be read by any tool that reads format 5, and graded the same way by any player. The guides, [Your first course](/course/first-course/) and the pages beside it, teach the same things by example. Where they differ, this page is right.

What a course's components can import from a player is [Player API 2](/spec/player-api/). What a learner's answers leave behind is [Attempt log 2](/spec/attempt-log/). The [conformance suite](/spec/#conformance) checks an implementation against all three.

## 1. A course

A course is a folder that holds a file named `parameter.toml` with a `[course]` table, and a source folder. Every path in a course is relative to the course folder and uses `/`.

```
parameter.toml          the manifest
src/                    the source folder: the course itself
  01-foundations/       a group
    02-equality/        a topic
      topic.mdx
      01-what-stays/    a question
        question.mdx
```

A course is only source. A tool that reads a course writes nothing into its source folder.

## 2. The manifest

`parameter.toml` is TOML. It holds a `[course]` table, a `[workspace]` table, or both. Any other top-level key is an error.

### `[course]`

| Key | Required | Value |
| --- | --- | --- |
| `name` | yes | `course` or `owner/course`. Each part is one or more lowercase ASCII letters, digits, and `-`, and does not start or end with `-`. The name identifies the course wherever its folder is. |
| `title` | yes | A string that is not blank once trimmed. |
| `format` | yes | The integer `5`. A tool refuses a format it does not read. |
| `description` | no | A string. |
| `src` | no | The source folder, a relative path inside the course. Default `src`. |
| `authors` | no | A list of strings. |
| `license` | no | A string, ideally an SPDX licence identifier. |
| `repository` | no | A string. |

An unknown key is an error, and so is a value of the wrong type. The **short name** is the part of `name` after the `/`, or the whole name when there is none.

### `[workspace]`

A workspace groups courses that share a repository.

| Key | Value |
| --- | --- |
| `members` | A list of relative paths to member courses. A path part may contain `*`, which matches any run of characters in one folder name. A folder that a pattern with `*` matches and that holds no `parameter.toml` with a `[course]` table is not a member. A path with no `*` that is not such a course is an error. |
| `course` | A table, `[workspace.course]`, of values members can share: `format`, `authors`, `license`, and `repository`. Any other key is an error. |

When the workspace's own manifest also has a `[course]` table, the workspace folder is a member too.

A member takes a shared value by writing `key.workspace = true` in place of the value, for any of the four shareable keys. It is an error to do so when no workspace lists the course as a member, or when the workspace's `[workspace.course]` does not set that key. A course's workspace is the first folder above it whose manifest has a `[workspace]` table whose members include the course.

## 3. Topics and questions

The source folder is walked, and every folder in it is one of four things:

| A folder that holds | Is |
| --- | --- |
| `topic.mdx` | a **topic** |
| `question.mdx`, and is below a topic | a **question** of that topic |
| neither | a **group**, which contributes its name to the names below it |

A folder whose name starts with `_` is a **draft**: no topic or question is looked for in it or below it. Its files can still be linked to, as snippets or components. A file or folder whose name starts with `.` is never read. Other files and folders are the course's to arrange, and are read only when something links to them (section 7).

These are errors:

- a topic inside another topic
- a question or a topic inside a question
- a `question.mdx` that is not below a topic, or that is in the same folder as a `topic.mdx`
- a `topic.mdx` or a `question.mdx` directly in the source folder
- a missing source folder, or a source folder with no topic
- a topic with no question

### Names

A folder's **name** is its folder name with any order number removed. An order number is one or more ASCII digits followed by `-` or `_` and at least one more character: `02-equality` is named `equality` with the number 2. A folder name that is only digits keeps them.

- A **topic's name** is the names of the folders from the source folder down to the topic, joined with `/`: `foundations/equality`.
- A **question's name** is its topic's name, `/`, and the names of the folders from the topic down to the question: `foundations/equality/harder/two-moves`.

Each part of a name is non-empty, is not `.` or `..`, and contains no whitespace, `\`, or `:`. A folder whose name breaks this is an error when a topic or a question is in it, and is ignored otherwise. Two topics with one name, or two questions of one topic with one name, are an error.

### Order

Order numbers decide between things that are otherwise equal. A topic's **order** is the list of numbers on the folders from the source folder down to it, outermost first, with a folder that has no number counted as after every number. It is empty when no folder on the path has a number. A topic's questions are in order by the same rule, then by name.

## 4. The two files

`topic.mdx` and `question.mdx` are each a **header** and a **body**. When the first line of the file is `+++`, the header is the TOML between it and the next line that is `+++`, and the body is everything after. Otherwise the header is empty and the whole file is the body. A header that is opened and never closed is an error.

The body is MDX, with the Markdown of GitHub: tables, struck-through text, task lists, footnotes, and autolinks. Section 7 says what it may link to.

### Topic header

Every key is optional. An unknown key is an error.

| Key | Value |
| --- | --- |
| `title` | A string. When it is missing or blank, the title is the topic's name. |
| `requires` | A list of topic names. No name twice. |
| `practice` | A list of topic names. No name twice. |
| `aliases` | A list of names the topic used to have. No name twice, and not the topic's own name. An alias that is a topic's name, or that two topics list, is an error. |

The body is the topic's **lesson**. An empty lesson is a warning.

### Question header

The header is required. It holds exactly one table, `[check]`, and may hold `practice` before it. An unknown key is an error. The body is the question's **prompt**, and is required.

```toml
practice = ["foundations/integers"]

[check]
kind = "custom"
pass = 0.6
```

| Key | Value |
| --- | --- |
| `practice` | A list of topic names this question exercises, besides its own topic and the topics its topic's `practice` names. No name twice. Section 5. |
| `[check]` | How the question is graded: a `kind`, the fields of that kind, and `pass`. |

`[check]` has a `kind`, the fields of that kind, and optionally `pass`. A field that belongs to another kind, or an unknown field, is an error.

| `kind` | Fields |
| --- | --- |
| `exact` | `accept`: a non-empty list of strings. A string listed twice is a warning. |
| `choice` | `choices`: two or more strings, none repeated. `answer`: one of the choices. |
| `self` | `criterion`: a non-empty string. |
| `custom` | none. The prompt must import or define a component, or it is an error. |

`pass` is the [pass mark](#6-results-and-grading): a number above 0 and at most 1. When it is missing it is 1, full marks. Any other value is an error.

## 5. Edges

The edges are facts about the content. Each says what one topic's material, or one question's, has to do with a topic.

- **`requires`**, on a topic: this topic builds on those. A learner needs them first. A study tool does not teach a topic before every topic it requires.
- **`practice`**, on a topic: answering any question of this topic exercises those topics.
- **`practice`**, on a question: answering this question exercises those topics too. A question exercises its own topic, every topic its topic's `practice` names, and every topic its own `practice` names.

What an answer counts for the topics it exercises is each study tool's to decide.

An edge names a topic that exists, or it is an error. A topic that names itself, and a question that names its own topic, are errors. Neither the `requires` edges nor the `practice` edges may form a cycle, where a question's `practice` counts as its topic's. A `practice` edge, on a topic or on one of its questions, to a topic that is not a direct or indirect `requires` of the topic is a warning, because a study tool may then teach the topic first.

An edge is only what it says. It does not carry through another edge.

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
| `custom` | whatever the component asks | what the component reports, through [Player API 2](/spec/player-api/#the-parameter-module) | what the component reports |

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
| `@course/name` | the path relative to the source folder |
| `parameter`, `react`, `react/jsx-runtime` | the modules a player provides ([Player API 2](/spec/player-api/#what-a-player-provides)) |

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

This is format 5. Format 4 ended every answer in one of four outcomes, Again, Hard, Good, and Easy, which were a memory model's grades. Format 5 ends it in a result, which says what was observed, and lets a question practise topics of its own. A change that makes a valid format 5 course invalid, or that changes how one is graded or named, is a new format number. A course says its format in `format`, and a tool says which formats it reads.
