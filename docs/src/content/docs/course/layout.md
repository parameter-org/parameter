---
title: Layout and names
description: The folder a course is, parameter.toml, the four names that mean something, and how topics and questions are named.
---

A course is a folder with a `parameter.toml`. Its topics and questions are in `src/`, each found by one file, and the rest of the layout is the author's. This page says where things go and what they are called. What goes inside the files is on [Topics and questions](/course/topics-and-questions/). `parameter new` writes a course to start from: see [The parameter command](/course/cli/#parameter-new).

```
parameter.toml                   makes this folder a course
README.md, LICENSE, ...          the project's own files
tsconfig.json, parameter.d.ts    for an editor
dist/                            what `parameter build` writes
src/                             the course
  components/                    shared components, by convention
  media/                         shared images and sound, by convention
  01-foundations/                a group: a folder with neither file
    01-integers/
      topic.mdx                  makes this folder a topic
      01-add-negatives/
        question.mdx             makes this folder a question
    02-equality/
      topic.mdx
      Balance.tsx                a component this topic and its questions use
      scale.svg
      both-sides.mdx             a snippet the lesson imports
      01-what-stays/
        question.mdx
      02-keep-it-level/
        question.mdx
        Pick.tsx                 a file only this question uses
      harder/                    a group of questions
        01-two-moves/
          question.mdx
    _fractions/                  a draft: not in the course
```

The course root holds the project: the manifest, a README, a licence, editor settings, and the build. Everything that is the course is in `src/`, in the way a crate is a `Cargo.toml` and a `src/`.

## The four names that mean something

| Name | Meaning |
| --- | --- |
| `parameter.toml` | Makes its folder a course, or a [workspace](/course/workspaces/). |
| `src/` | The course's source folder: where topics are found, and what `@course/` means in a link. Another name can be set with `src` in `parameter.toml`. |
| `topic.mdx` | Makes its folder a topic, and holds the topic's lesson. |
| `question.mdx` | Makes its folder a question, and holds the prompt. A question belongs to the topic it is inside. |

That is the whole layout. The tools walk `src/` and find every `topic.mdx`, then every `question.mdx` below each topic, at any depth. Every other file and folder is the author's to name and arrange.

This is how a site builder that goes by file names works, such as Next.js with `page.tsx`. A folder is content because of the file in it, and anything else can sit beside that file without being mistaken for content.

## Three rules

1. **A topic cannot be inside a topic.**
2. **A question cannot be inside a question**, and a topic cannot be inside one either.
3. **A question is inside a topic.** A `question.mdx` with no topic above it is an error, and so is one in the same folder as a `topic.mdx`.

Everything else is allowed. A folder that holds neither file is a **group**, whether it is above the topics or between a topic and its questions. Groups nest as deep as the author likes. A group has no file of its own and no settings. It is only a part of the names beneath it. A folder with no topic in it, such as `src/components/`, is a group with nothing to name, so its name can be anything.

## What else can be in a topic or a question

Anything. A component, an image, a sound, another `.mdx` file used as a snippet, a folder of pictures, notes. A file is read only when a lesson or a prompt [links](/course/components/#links) to it.

Keep a file beside the thing that uses it. A component one question uses goes in that question's folder. One the whole topic uses goes in the topic's folder. One that several topics use goes in a folder of its own in `src/`. `components/` and `media/` are what the examples call those, and nothing looks for them.

A course folder is only source. Nothing writes into it except `parameter build`, into `dist/`. The learner's progress is kept by the app, elsewhere.

## `parameter.toml`

```toml
[course]
name = "someone/equations"
title = "Linear equations"
description = "Solving for x, from adding integers to an unknown on both sides."
format = 4
authors = ["Sam"]
license = "CC-BY-4.0"
repository = "https://example.org/someone/equations"
```

| Key | Required | Value |
| --- | --- | --- |
| `name` | yes | The course's name: `course`, or `owner/course`. Lowercase letters, digits, and `-`. It stays the same wherever the folder is: tools refer to the course by it, and the app keeps the learner's progress under it. |
| `title` | yes | The course's name as people read it. Not blank. |
| `format` | yes | `4`: the version of this layout and of what a course may import, not an edition of the course. A tool says which formats it reads. |
| `description` | no | One or two sentences. |
| `src` | no | The source folder, relative to the course. The default is `src`. |
| `authors` | no | A list of names. |
| `license` | no | The licence of the course's content, ideally an [SPDX identifier](https://spdx.org/licenses/) such as `CC-BY-4.0` or `MIT`. |
| `repository` | no | Where the course's source is. |

An unknown key is an error, and so is a key of the wrong type. In a workspace, `format`, `authors`, `license`, and `repository` can be taken from the workspace with `key.workspace = true`: see [Several courses in one repository](/course/workspaces/).

## Names

A topic's name is its folder's path under `src/`, such as `foundations/equality`. `requires` and `practice` refer to a topic by this name.

A question's name is its topic's name and then its folder's path under the topic: `foundations/equality/keep-it-level`, or `foundations/equality/harder/two-moves` for one in a group. That name is the question's identity, and it is what the [attempt log](/study/attempts/) stores.

Identity is the path, in the way a page on a site is its address. There is no id inside a file. A folder can be copied to start a new topic or a new question, and the copy is a different thing because it is in a different place.

Each part of a name is non-empty, is not `.` or `..`, and has no whitespace, backslash, or `:`. That is the whole rule. By convention a name is lowercase words joined by hyphens, and a component file starts with a capital letter.

### Numbers order things and are not part of the name

A folder may start with a number and a hyphen, or a number and an underscore. The number is removed from the name.

```
src/01-foundations/02-equality/                     the topic foundations/equality
src/01-foundations/02-equality/03-keep-it-level/    the question foundations/equality/keep-it-level
```

The number says what comes first among things that are otherwise equal. Renumbering a folder does not rename what is in it, so nothing that refers to it changes and no progress is lost. A name that is only a number, such as `01`, stays as it is.

`requires` is the hard rule and the numbers are not. The scheduler never teaches a topic before its prerequisites, whatever the numbers say. Among topics that are ready at the same time, the lower number is taught first. A topic with a number comes before a topic without one.

Questions are asked in number order, then in name order. A group of questions takes its place among them by its own number.

Two folders that come to the same name, such as `01-equality` and `02-equality`, are an error.

### An underscore keeps something out

A folder whose name starts with `_` is not read for topics or questions, and nothing inside it is. It is for a draft. A file inside it can still be linked to. A name that starts with `.` is hidden and is never read.

### Renaming

Moving a topic to another group, or renaming its folder, changes its name. A topic that is renamed lists its old names in [`aliases`](/course/topics-and-questions/#topic-file), and attempts logged under an old name still count.

A question that is renamed or moved loses its own name in the log and keeps its credit: the logged path still names the topic, and the scheduler keeps memory by topic. [Attempt log](/study/attempts/#joining-a-line-to-the-course) gives the exact rule.
