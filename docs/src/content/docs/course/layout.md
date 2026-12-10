---
title: Layout and names
description: The folder a course is, what each file and folder means, and how topics and questions are named.
---

A course is a folder. This page says where things go and what they are called. What goes inside the files is on [Topics and questions](/course/topics-and-questions/).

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

Everything else is the author's to arrange. `components/` and `media/` are a convention, used by the examples. The app does not look for them. A file is wherever something [links](/course/components/#links) to it.

A course folder is only source. The app writes nothing into it: the learner's progress and the built course are kept elsewhere.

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

## One rule for files and folders

A thing is a file until it needs files of its own. Then it is a folder of the same name.

A question that is only a prompt is `questions/what-stays.mdx`. A question that brings a component or a picture is `questions/keep-it-level/question.mdx`, with its files beside it. Both are named the same way, so a question can grow from one form to the other and keep its name and its progress.

A topic always owns other things, its questions, so a topic is always a folder.

## Names

A topic's name is its path under `topics/`, such as `foundations/equality`. `requires` and `practice` refer to a topic by this name.

A question's name is its topic's name and then its own: `foundations/equality/keep-it-level`. That path is the question's identity, and it is what the [attempt log](/reference/attempts/) stores.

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

Moving a topic to another group, or renaming its folder, changes its name. A topic that is renamed lists its old names in [`aliases`](/course/topics-and-questions/#topic-file), and attempts logged under an old name still count.

A question that is renamed loses its own name in the log and keeps its credit: the logged path still names the topic, and the scheduler keeps memory by topic. [Attempt log](/reference/attempts/#joining-a-line-to-the-course) gives the exact rule.
