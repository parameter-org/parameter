---
title: Course layout
description: The folder a course is, the files in it, and the graph the library builds from them.
---

A course is a folder. This page is the one description of its layout. Other pages link here.

```
course.toml
components/                    shared components, by convention
media/                         shared images and sound, by convention
topics/
  01-foundations/              a group: a folder with no topic.mdx
    01-integers/               a topic: a folder that holds topic.mdx
      topic.mdx                header, then the lesson
      questions/
        add-negatives.mdx      a question that is one file
    02-equality/
      topic.mdx
      Balance.tsx              a component this topic and its questions use
      scale.svg
      questions/
        what-stays.mdx
        keep-it-level/         a question that owns files
          question.mdx
          Pick.tsx
    _fractions/                the author's own: not in the course
```

## The five names that mean something

| Name | Meaning |
| --- | --- |
| `course.toml` | The course record, at the root. |
| `topics/` | Where topics live. |
| `topic.mdx` | Makes its folder a topic, and holds the topic's lesson. |
| `questions/` | A topic's questions. |
| `question.mdx` | Makes its folder, inside `questions/`, a question. |

Everything else is the author's to arrange. `components/` and `media/` are a convention, used by the examples. The app does not look for them. A file is wherever something links to it.

## One rule for files and folders

A thing is a file until it needs files of its own. Then it is a folder of the same name.

A question that is only a prompt is `questions/what-stays.mdx`. A question that brings a component or a picture is `questions/keep-it-level/question.mdx`, with its files beside it. Both are named the same way, so a question can grow from one form to the other and keep its name and its progress.

A topic always owns other things, its questions, so a topic is always a folder.

## Names

A topic's name is its path under `topics/`, such as `foundations/equality`. `requires` and `practice` refer to a topic by this name.

A question's name is its topic's name and then its own: `foundations/equality/keep-it-level`. That path is the question's identity, and it is what the [attempt log](/protocol/attempts/) stores.

Identity is the path, in the way a page on a site is its address. There is no id inside a file. A file can be copied to start a new topic or a new question, and the copy is a different thing because it is in a different place.

A name is lowercase words joined by hyphens. A component file starts with a capital letter. Each part of a name is non-empty, is not `.` or `..`, and has no whitespace, backslash, or `:`.

### Numbers order things and are not part of the name

A folder or a question file may start with a number and a hyphen. The number is removed from the name.

```
topics/01-foundations/02-equality/     the topic foundations/equality
questions/03-keep-it-level/            the question .../keep-it-level
```

The number says what comes first among things that are otherwise equal. Renumbering a folder does not rename the topic, so nothing that refers to it changes and no progress is lost. A name that is only a number, such as `01`, stays as it is.

`requires` is the hard rule and the numbers are not. The scheduler never teaches a topic before its prerequisites, whatever the numbers say. Among topics that are ready at the same time, the lower number is taught first. A topic with a number comes before a topic without one.

Questions are asked in number order, then in name order.

Two folders that come to the same name, such as `01-equality` and `02-equality`, are an error.

### An underscore keeps something out

A file or folder whose name starts with `_` is not a topic and not a question. It is for a draft topic, a snippet that lessons import, or the author's notes. It can still be linked to. A name that starts with `.` is hidden and is never read.

### Groups

A folder under `topics/` that holds no `topic.mdx` is a group. Groups nest. A group has no file of its own and no settings. It is only a part of the names beneath it.

A topic cannot hold another topic. It is an error for a `topic.mdx` to be anywhere below a folder that already has one.

### Renaming

Moving a topic to another group, or renaming its folder, changes its name. A topic that is renamed lists its old names in `aliases`, and attempts logged under an old name still count. A question that is renamed loses its own name in the log and keeps its credit: the logged path still names the topic, and the scheduler keeps memory by topic.

## Two parts to every content file

A topic file and a question file are each one `.mdx` file in two parts.

The **header** is TOML between two lines of `+++`. It holds everything the scheduler needs: the edges of the graph, and how a question is graded. The library reads headers and never runs course code.

The **body** is everything after the header. It is [MDX](https://mdxjs.com): Markdown that can also import and use components. The app builds it and shows it.

That split is what lets a course teach anything and still be scheduled the same way as every other course. A lesson can draw whatever it likes. What it requires, what it practices, and what counts as a correct answer are data.

## `course.toml`

```toml
format = 3
id = "anneal/equations"
title = "Linear equations"
description = "Solving for x, from adding integers to an unknown on both sides."
```

| Key | Required | Value |
| --- | --- | --- |
| `format` | yes | `3`. It is the version of this layout and of what a course may import, not an edition of the course. |
| `id` | no | A name for the course that stays the same wherever its folder is, such as `someone/intervals`. The app keeps the learner's progress under it. Letters, digits, `-`, `_`, `.`, and `/`. Without it, progress is tied to where the folder is. |
| `title` | yes | The course's name, shown by the app. Not blank. |
| `description` | no | One or two sentences. |

An unknown key is an error.

## Topic file

```mdx
+++
title = "One-step equations"
aliases = ["one-step"]
requires = ["foundations/equality", "foundations/integers"]
practice = ["foundations/equality"]
+++

One operation stands between you and x. Undo it on both sides.
```

Every key is optional, and an unknown key is an error. A topic with no prerequisites and the default title can leave the header out and start with the lesson.

| Key | Value |
| --- | --- |
| `title` | What the learner sees. When it is omitted or blank, the title is the topic's name. |
| `aliases` | Names this topic used to have. An alias is not the topic's own name and is not listed twice. An alias that is the name of a topic, or that two topics both list, is an error. An alias is only for the log. Other files use the current name. |
| `requires` | Names of the topics that must all have been learned before this one is taught. No name twice. The edge carries no credit. |
| `practice` | Names of earlier topics that answering a question here exercises. No name twice. |

A `practice` edge says that a recall on this topic is also a review of the earlier one. The earlier topic gets an ordinary review at that moment, as if it had been asked and answered. So name a topic here only when every question of this topic really does exercise it. A topic that some questions touch and others do not is left out.

An edge is exactly what it says. It does not carry on through another edge: if this topic practices `equality`, and `equality` practices `integers`, a recall here reviews `equality` and not `integers`. Name both when both are exercised.

A practice edge normally follows the prerequisites: the earlier topic is a prerequisite, or a prerequisite of one. That is not required. The validator warns when it is not so, because the scheduler may then give this topic before the earlier one has been taught, and the edge does nothing until it has.

The body is the lesson. The app shows it the first time the topic comes up. A topic with an empty body is a warning.

## Question file

```mdx
+++
[check]
kind = "exact"
accept = ["660", "660 Hz"]
+++

A note is 440 Hz. What frequency is a perfect fifth higher?
```

The header is required and holds one table, `[check]`. The body is the prompt, and is required. An unknown key is an error.

| `kind` | Fields | What happens |
| --- | --- | --- |
| `exact` | `accept`, a non-empty list | The app shows a text field and compares the reply with each accepted string. |
| `choice` | `choices`, two or more with none repeated, and `answer`, one of them as written | The app shows one button per choice. |
| `self` | `criterion`, non-empty text | The person writes an answer, sees the criterion, and rates their answer against it. |
| `custom` | none | A component in the body takes the answer and reports the rating. |

The table is closed. A field that belongs to another kind is an error, and the message names the question, the kind, and the field.

The answer key for `exact` and `choice` is in the header, so the library grades them and the key is not sent to the screen before the answer.

## The rating layer

Everything a learner sees is MDX. The app adds one thing: a question ends in one rating.

The rating is one of the four [FSRS ratings](/protocol/attempts/#a-line). For `exact` and `choice`, the app draws the answer area, and a right answer is Good and a wrong one is Again. For `self`, the person picks one of the four. For `custom`, a component in the prompt reports it:

```tsx
import { Rating, useAttempt, useKeys } from "anneal"

export default function Pick({ options, answer }) {
  const { submit, done } = useAttempt()
  const pick = (option) => submit(option === answer ? Rating.Good : Rating.Again)

  // A digit picks the option in that place.
  useKeys((event) => {
    const option = options[Number(event.key) - 1]
    if (done || !option) return false
    pick(option)
    return true
  })

  return options.map((option) => (
    <button key={option} disabled={done} onClick={() => pick(option)}>
      {option}
    </button>
  ))
}
```

`anneal` provides three things.

| Name | What it is |
| --- | --- |
| `Rating` | `Rating.Again`, `Rating.Hard`, `Rating.Good`, `Rating.Easy`: the numbers 1 through 4. |
| `useAttempt()` | `submit(rating)` reports how the question went. It counts once, and only for the question on screen. `done` is true once the question has been answered, and always true in a lesson, where nothing is rated. |
| `useKeys(handler)` | The handler gets each key press while this component's card is the current one, before the app's own shortcuts. Returning true takes the key. Typing in a text field is never passed on. |

The pointer and the trackpad need nothing from `anneal`. A component is part of the page, and gets those events on its own elements.

The scheduler sees the rating and nothing else about the question.

A `custom` question whose body neither imports nor defines a component is an error, because nothing in it could report a rating.

## Links

A file links to another file the ordinary way.

| Written as | Leads to |
| --- | --- |
| `./Balance`, `scale.svg` | a file beside the file the link is written in |
| `../Balance`, `../../Balance` | a file further up |
| `@course/components/Listen` | a file from the course root, wherever the link is written |
| `anneal` | what the app provides to a course |
| `react` | React, which the app provides |

A link is a path on disk, with its numbers: `../../01-foundations/02-equality/Balance`. It is not a topic name. For something more than one topic uses, `@course/` keeps the link the same when a folder is renumbered.

Two limits. A link stays inside the course folder and does not enter a hidden folder. And nothing else can be imported: there are no packages to install, so a course is only its own folder.

What a link can lead to:

- **A component**: a `.tsx`, `.ts`, `.jsx`, or `.js` file, written for React. The extension may be left off. A component may import other components by the same rules, with `import` or with `import()`. An `import()` names its file as a plain string, so the build can follow it.
- **A snippet**: another `.mdx` file, used like a component. The extension is written. Name it with a leading `_` when it sits where it could be taken for a question.
- **An image, a sound, or a video**: shown with Markdown's image syntax. A sound or a video becomes a player. Write a description between the square brackets. An image without one is a warning.

```mdx
import Balance from "./Balance"
import BothSides from "@course/snippets/both-sides.mdx"

![A balance with a pan on each side, level](scale.svg)

<Balance left="x + 5" right="2 + 5" />

<BothSides />
```

A component runs with the app's own privileges. A course is code, in the way a browser extension is, and opening a course from someone else means trusting them.

## Editor support

A course can carry a `tsconfig.json`, which tells an editor what `@course/` means and that components are React. It also lists `anneal.d.ts`, the description of the `anneal` module, which is one file in this repository, `types/anneal.d.ts`. The examples point at it there, and a course kept somewhere else copies it. Without these an editor marks correct components as errors.

The build only removes types and does not check them. `npm run check:courses` does, for a course that has a `tsconfig.json`.

## What the graph keeps

The library builds a graph of topics. Lessons, prompts, and checks are not vertices. Each question belongs to exactly one topic.

`Graph` construction fails when:

- the graph has no topics
- a topic name or a question id is empty
- a topic name or a question id is repeated
- a topic has no questions
- a prerequisite is missing or is the topic itself
- a practice endpoint is missing, a topic practices itself, or the same `(topic, earlier)` pair is repeated
- the prerequisite edges or the practice edges contain a cycle

Depth is `0` for a topic with no prerequisites. Otherwise it is one more than the deepest prerequisite. Depth uses `requires` only.

## Validating a course

There are two checks, because there are two kinds of content.

**The folder and the headers** are read in one pass, in `crates/anneal-core`. The pass finds every topic and question, reads each header, checks that every link in a body leads to a file in the course, and then checks the graph. It keeps going after a problem, so one bad file does not hide the next. The app loads a course from this pass and refuses the course when the pass reports an error.

```
cargo run -p anneal-core --bin anneal-validate -- examples/equations
```

**The bodies and the components** are checked by building them, as the [builder](/design/builder/) page describes. This checks the types of the components, runs the build the app runs on every lesson and question, then renders each one once. A type error, a syntax error, or a component that throws is found before a learner meets it.

```
npm run check:courses -- examples/equations
```

Both commands take one or more course folders, print `ok:` for a clean course, and exit 1 on any error. The app runs the pass and the build when it opens a course, and lists what either found before the first lesson.

An error from the pass is something the app refuses:

- `course.toml` missing, not that record, another format, or with an `id` that is not usable
- an `.mdx` file in a group, which is not in any topic
- a topic with no question
- two folders that come to the same topic name, or two files that come to the same question
- a topic inside a topic
- a folder in `questions/` with no `question.mdx`
- a header that is not the record above, or that is opened and never closed
- a question with no header or no prompt
- a link to a file that is not there, or that leaves the course
- an import of anything else
- a `custom` question with no component
- a repeated choice button
- an alias that clashes with a topic or with another alias
- anything `Graph` construction refuses

A warning is something the app accepts and the author probably did not mean:

- a topic with no lesson
- a practice edge to a topic that is not a direct or indirect prerequisite
- an image with no description
- a repeated string in `accept`
