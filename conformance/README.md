# Conformance

Cases that check an implementation against the specifications in `docs/src/content/docs/spec/`: the course format, the player specification, and the log, as this version of Parameter has them. Every case is data, so an implementation in any language can run them. `cargo test --workspace` runs them all: `parameter-course` the course and grading cases, `parameter-log` the log cases, and `parameter-compiler` the compile and build cases.

```
course/valid/<case>/      a course that is valid
course/invalid/<case>/    a course with one mistake
grading.json              checks, answers, and the result each answer earns
log/<case>/               a course and a log folder, and the course's answers and lessons once read, merged, and joined
compile/<case>/           a body, and whether it compiles
build/<case>/             a course whose components import files, and whether it builds
```

## `course/valid/<case>/`

| File | Is |
| --- | --- |
| `case.json` | `about`, what the case shows, and `course`, the course's folder inside the case. |
| `expected.json` | What the course holds, in the shape below. |

An implementation passes when it loads the course with no error, and what it found equals `expected.json` as JSON. Warnings are allowed. Numbers compare as numbers.

`expected.json` is an object:

| Field | Is |
| --- | --- |
| `parameter` | The manifest's `parameter`, the version of Parameter the course is written for, as written: `"0.1"`. |
| `title`, `description` | From the manifest. `description` is `""` when the manifest has none. |
| `topics` | Every topic, in the course's [order](../docs/src/content/docs/spec/course.md#order). |
| `moved` | The course's history from `parameter.lock`, oldest first: each record's `from` and `to`. Empty when the course has no `parameter.lock`. |

Each topic has `name`, `title`, and `requires`, as in the course; `lesson`, the course path of its `topic.mdx`, or `null` when the lesson is empty; and `questions`, in order.

Each question has `name`; `prompt`, the course path of its `question.mdx`; `pass`, `1` when the header does not set it; and `kind`, how it is answered, with what the body says beside it: `choice` with `options`, each option's text, and `correct`, the place of the one marked correct, from 0; `input` with `accept`, its `answer` as a list; or `custom`, for a question a component answers.

## `course/invalid/<case>/`

`case.json` has `about`, `course`, and `error_in`: a list of course paths. An implementation passes when it refuses the course and reports an error in one of the paths. More than one path is listed where the specification leaves the choice open, as with a cycle, which could be reported at either topic.

## `grading.json`

A list. Each entry has `about`; `question`, a whole `question.mdx`, header and all; an `answer` with any of `text`, the typed answer, `choice`, the place of the option picked, from 0, `score`, and `response`, what a component answers with; and `result`:

| `result` | Means |
| --- | --- |
| `{ "score", "passed", "response"? }` | The answer earns that result. Scores compare as numbers, so `1` and `1.0` are one score. A `response` is compared when the case gives one. |
| `"error"` | The answer is not an answer, such as empty text, an option that is not there, or a score outside 0 to 1. |

An implementation passes when it reads each question with no error, and grades each answer to the result given.

## `log/<case>/`

`case.json` has `about`, `course`, `source`, the source the course is identified by, `log`, the log's folder, `answers`, `lessons`, and `skipped`. An implementation passes when it reads every file of the folder and merges them as the specification says, and the answers and the lessons whose `course` is `source`, joined to the course, equal `answers` and `lessons`, in the specification's order and with every field they have, and it skipped `skipped` lines. Numbers compare as numbers.

The cases cover merging the files of several sessions and devices, a sync tool's copy, retractions, a line cut short, other courses in the same log, files that are not part of the log, lines that are skipped, a kind from a later version, lessons, and joining lines to a course whose topics moved.

## `compile/<case>/`

`case.json` has `about`, `body`, the body's file, and `compiles`: `true` for a body in the dialect the course format pins, and `false` for one an implementation refuses, such as a link to a file, an HTML comment, an unclosed tag, or a component neither imported nor defined. A body named `question.mdx` is a question's own file, and is given the question elements.

An implementation passes when it compiles each body marked `true` and refuses each marked `false`. What a body renders to is defined by MDX 3 and GitHub's Markdown, whose own tests cover it.

## `build/<case>/`

`case.json` has `about`, `course`, and `error_in`: a list of course paths, empty for a course that builds. An implementation passes when it loads and builds the course, every lesson, prompt, and component and every file they import, with no error when `error_in` is empty, and otherwise reports an error in one of the paths.

The cases cover what a component can import: another component or script, a type, a stylesheet, JSON, media, `parameter` and `react`, a snippet, and a component loaded later with `import()`, and the ways each can fail. An import that nothing uses is removed when a component is compiled, as TypeScript removes it, so a case uses what it imports.

## Adding a case

A change to a specification comes with the cases that show it. Write the case by hand. For a valid course, `PARAMETER_BLESS=1 cargo test -p parameter-course --test conformance` writes its `expected.json`. Read what it wrote against the specification before committing it: a case written by the implementation only shows the implementation agrees with itself.

Not covered by data: a player at run time, which needs the player to test. `player/` is a course for that: open it in a player, and every card says whether the player passed.
