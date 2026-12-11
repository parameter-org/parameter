---
title: Course format 7
description: The specification of a course - its folder, its manifest, its topics and questions, the one edge between topics, what a question observes about an answer, and what is an error.
---

This is the specification of a Parameter course, format 7. A course that follows it can be read by any tool that reads format 7, and graded the same way by any player. The guides, [Your first course](/course/first-course/) and the pages beside it, teach the same things by example. Where they differ, this page is right.

What a course's components can import from a player is [Player API 5](/spec/player-api/). What a learner's answers leave behind is [Attempt log 2](/spec/attempt-log/). The [conformance suite](/spec/#conformance) checks an implementation against all three.

## 1. A course

A course is a folder that holds `parameter.toml` and a folder named `src`, and usually `parameter.lock`. Every path in a course is relative to the course folder and uses `/`.

```
parameter.toml          the manifest
parameter.lock          the history of its topics' names (section 9)
src/                    the course itself
  01-foundations/       a group
    02-equality/        a topic
      topic.mdx
      01-what-stays/    a question
        question.mdx
```

A course is only source. A tool that reads a course writes nothing into `src/`.

### Where a course comes from

A course is identified by where it comes from, its **source**, and by nothing written in its files, so a copy or a fork of a course needs no edit to be a course of its own.

- A course in a Git repository with a remote comes from that repository and its folder in it. The source is the remote's address without its scheme, user, or `.git`, then `/` and the folder's path in the repository when it is not the repository's root: `https://github.com/someone/music.git` and `git@github.com:someone/music.git` are both `github.com/someone/music`, and the course in its folder `intervals` is `github.com/someone/music/intervals`. The remote is the one named `origin`, or else the first.
- Any other course comes from its folder, and its source is the folder's full path.

A version of a course is a Git tag in its repository, and not part of its source.

## 2. The manifest

`parameter.toml` is TOML with one table, `[course]`. Anything else in it is an error.

```toml
[course]
title = "Linear equations"
format = 7
```

| Key | Required | Value |
| --- | --- | --- |
| `title` | yes | A string that is not blank. |
| `format` | yes | The integer `7`. A tool refuses a format it does not read. |
| `description` | no | A string. |

An unknown key is an error, and so is a value of the wrong type. The manifest does not name the course: its [source](#where-a-course-comes-from) does.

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

A folder may start with an **order number**: digits and a `-`. It is not part of the folder's name, so `02-equality` is named `equality`.

- A **topic's name** is the names of the folders from `src/` down to the topic, joined with `/`: `foundations/equality`.
- A **question's name** is its topic's name, `/`, and the names of the folders from the topic down to the question: `foundations/equality/harder/two-moves`.

A folder that holds a topic or a question, or is on the way to one, must have a name that is a name part, or it is an error. Any other folder may be named anything. Two topics with one name, or two questions of one topic with one name, are an error.

A name is a path, so renaming or moving a topic's folder changes its name. Section 9 says how a course records that, so a learner's progress follows the topic.

### Order

Folders sort the way a file browser sorts them: runs of digits compare as numbers, and the rest as text, so `2` comes before `10` and `9-scales` before `10-chords`. Topics are in the order of their paths, folder by folder, and so are a topic's questions. Order numbers are only a way to choose that order.

## 4. The two files

`topic.mdx` and `question.mdx` are each a **header** and a **body**. When the first line of the file is `+++`, the header is the TOML between it and the next line that is `+++`, and the body is everything after. Otherwise the header is empty and the whole file is the body. A header that is opened and never closed is an error.

The body is MDX, in the dialect below. Section 7 says what it may link to.

### The body

A body is **MDX 3**: Markdown, with JSX, JavaScript expressions in braces, and `import` and `export` statements. On top of CommonMark, its Markdown has **GitHub's extensions**, and no others: tables, struck-through text (`~~gone~~`), task lists, footnotes, and a bare `https://` or `www.` address as a link.

- **The header is not part of the body.** From the first `+++` line through the closing one is front matter, which the compiler steps over, so a line number in an error is a line of the whole file.
- **Tags are JSX, not HTML.** A lowercase tag is an HTML element and has to be closed. Attributes are JSX, so a class is `className`. An HTML comment, `<!-- … -->`, is an error: a comment is `{/* … */}`.
- **A capitalised tag is a component.** It has to be imported (section 7) or defined in the body with a named export, `export function Tap() { … }`. One that is neither is an error when the body is rendered. `export default` is not a component: in MDX it wraps the whole body as a layout.
- **The JSX is compiled for React's automatic runtime,** so a compiled body imports `react/jsx-runtime`, which a player provides ([Player API 5](/spec/player-api/)).

A body, compiled, is a component. **Rendered with nothing answered, and with no components given to it, it is the HTML that MDX 3 and GitHub's Markdown make of it:** `**strong**` is `<strong>`, a table is a `<table>` with a `style` for each column's alignment, a task is a disabled checkbox, and a footnote is a numbered link to a section at the end. The [rendering cases](/spec/#conformance) show each feature, and they are the measure: a compiler reads the dialect when it gives each case's HTML, or refuses its body at the step the case names. Parameter's own builder compiles bodies with [Sätteri](https://github.com/bruits/satteri)'s MDX compiler, and a player may use any compiler that passes them. The one thing a player changes is an image's address: a Markdown image keeps its path as written, and a player turns that into an address it can load.

Anything a renderer adds that the body did not say, such as a hint to preload an image, or a line break between two elements, is not part of the result.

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
kind = "custom"
pass = 0.6
```

The header is required. It holds a `kind`, the fields of that kind, and optionally `pass`. A field that belongs to another kind, or any other key, is an error. The body is the question's **prompt**, and is required.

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
| `response` | Optional. What the learner gave, as text: the typed answer, the choice, or what a component says they did. For the record. |

An answer **passed** when its score reached the question's pass mark, `pass`. The author decides how good is good enough, in the question's header, and a tool works out whether an answer passed from the two.

Anything else about an answer is the player's to record, not the question's: how long it took, which a question cannot see, or how hard it felt, which a player can ask the learner. [Attempt log 2](/spec/attempt-log/#an-attempt) has a place for both.

Each kind of check gives its score this way:

| `kind` | The learner gives | `score` | `response` |
| --- | --- | --- | --- |
| `exact` | non-empty text | 1 when it [matches](#61-matching) any string in `accept`, 0 otherwise | the text |
| `choice` | one of the choices | 1 when it matches `answer`, 0 otherwise | the choice |
| `self` | text, then, after seeing the criterion, a judgment of how much of it the answer meets: not at all, partly, or fully | 0, 0.5, or 1 | the text |
| `custom` | whatever the component asks | what the component reports, through [Player API 5](/spec/player-api/#the-parameter-module) | what the component reports |

A score sent with an `exact` or `choice` answer is ignored: the check works it out. A score outside 0 to 1 is not a result, and is refused.

A player may show the accepted answer, the right choice, or the criterion without the learner answering. That is not an answer and has no result.

### 6.1 Matching

A given string matches an expected one when they are equal after each is trimmed, has every run of whitespace made one space, and is made lowercase. An empty given string matches nothing.

Nothing else is done: `x=4` does not match `x = 4`, `4` does not match `x = 4`, and `0.5` does not match `1/2`. An author lists each form an answer may take in `accept`, and a check that needs more, such as comparing numbers, is a [`custom`](#question-header) question.

## 7. Links

A body or a component links to other files of the course. A link is written in one of three forms:

| Form | Leads to |
| --- | --- |
| `./name`, `../name`, or a bare relative path in a Markdown image | the path relative to the folder of the file it is written in |
| `@course/name` | the path relative to `src/` |
| `parameter`, `react`, `react/jsx-runtime` | the modules a player provides ([Player API 5](/spec/player-api/#what-a-player-provides)) |

A link that leaves the course folder, or enters a folder whose name starts with `.`, is an error. An import of anything else, such as a package name, is an error.

A path leads to the file at that path, so a link names the file with its extension: `./Balance.tsx`, not `./Balance`. A link to a file that does not exist is an error.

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

## 9. History: `parameter.lock`

`parameter.lock` records what became of each topic name that has left the course, so a tool can join a learner's old answers to the topics they are about now. It is written by a tool, `parameter lock`, and not by hand, and it is kept with the course. A course without one is valid, and a topic that moves in it starts learners over.

```toml
[[moved]]
from = "frame"
to = ["intervals/frame"]

[[moved]]
from = "equality"
to = ["balance", "both-sides"]

[topics]
"balance" = ["weigh-it"]
"both-sides" = ["add-to-both", "subtract-from-both"]
"intervals/frame" = ["frame-on-d", "the-middle-note"]
```

It is TOML with two keys, and anything else in it is an error.

| Key | Value |
| --- | --- |
| `moved` | A list of records, oldest first. Each has `from`, a topic name that left the course, and `to`, the list of names it became. |
| `topics` | Every topic when the file was last written, each with the list of its questions' names under it. A tool uses it to tell what has changed since. |

One kind of record says everything that can happen to a topic:

| `to` holds | The topic was |
| --- | --- |
| one name | renamed or moved |
| several names | split into those topics |
| no names | removed |

Two records that lead to the same name are a merge.

### Following a name

A tool finds the topics a name stands for now this way:

1. A name that is a topic of the course is that topic, whatever the history says. A name used again means the topic that has it now.
2. Otherwise, every record whose `from` is the name leads to each name in its `to`, and each of those is followed in the same way, until it reaches topics of the course. A name already followed is not followed again.

A name may lead to several topics, after a split, or to none, after a removal or when the history does not know it.

### What is an error

A name in a record that is not a usable topic name, a `to` that names something that is not a topic of the course, not the `from` of a record, and not in `topics`, and a record whose `to` holds its own `from`, are errors. A course whose topics differ from the ones `topics` records is a warning: the lock file is out of date. A player opens such a course. A tool for authors may refuse it, so that every move is recorded before a course is published.

## Versions

This is format 7. A change that makes a valid format 7 course invalid, or that changes how one is graded or named, is a new format number. A course says its format in `format`, and a tool says which formats it reads.

| Format | Changed |
| --- | --- |
| 7 | Simpler again. The body's dialect, MDX 3 with GitHub's Markdown, is pinned, with rendering cases. A course is identified by its source and the manifest has no `name`. `parameter.lock` records what became of moved topics. A question's header has no `[check]` table. Folders sort as a file browser sorts them, and a topic has no list of order numbers. A typed answer is matched only after trimming, spacing, and case. A result is a score and a response. A link names its file's extension. The manifest has no `authors`, `license`, or `repository`. |
| 6 | No `practice` edges, no `aliases`, no workspaces, and the source folder is always `src/`. A name part is lowercase letters, digits, and `-`. |
| 5 | An answer ends in a result, a score and whether it passed a pass mark, in place of format 4's four grades. |
