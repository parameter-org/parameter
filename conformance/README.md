# Conformance

Cases that check an implementation against the specifications in `docs/src/content/docs/spec/`: the course format, the Player API, and the attempt log, as this version of Parameter has them. Every case is data, so an implementation in any language can run them. `parameter-course` and `parameter-study` run them all in `cargo test`.

```
course/valid/<case>/      a course that is valid
course/invalid/<case>/    a course with one mistake
grading.json              checks, answers, and the result each answer earns
log/<case>/               a course and a log, and the log once read and joined
render/<case>/            a body, and the HTML it renders to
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
| `topics` | Every topic, in the course's [order](../docs/src/content/docs/spec/course-format.md#order). |
| `moved` | The course's history from `parameter.lock`, oldest first: each record's `from` and `to`. Empty when the course has no `parameter.lock`. |

Each topic has `name`, `title`, and `requires`, as in the course; `lesson`, the course path of its `topic.mdx`, or `null` when the lesson is empty; and `questions`, in order.

Each question has `name`; `prompt`, the course path of its `question.mdx`; `kind`, with that kind's fields beside it as in the header (`exact` with `accept`, `choice` with `choices` and `answer`, `self` with `criterion`, or `custom` alone); and `pass`, `1` when the header does not set it.

## `course/invalid/<case>/`

`case.json` has `about`, `course`, and `error_in`: a list of course paths. An implementation passes when it refuses the course and reports an error in one of the paths. More than one path is listed where the specification leaves the choice open, as with a cycle, which could be reported at either topic.

## `grading.json`

A list. Each entry has `about`, a `check` in the shape a question has in `expected.json`, `kind` and its fields and the `pass` mark, an `answer` with any of `text`, `choice`, `score`, and `response`, and `result`:

| `result` | Means |
| --- | --- |
| `{ "score", "passed", "response"? }` | The answer earns that result. Scores compare as numbers, so `1` and `1.0` are one score. A `response` is compared when the case gives one. |
| `null` | The answer is accepted and has no result yet: a `self` answer before the learner judges it. |
| `"error"` | The answer is not an answer, such as empty text, or a score outside 0 to 1. |

## `log/<case>/`

`case.json` has `about`, `course`, `log`, the log's file, and either `attempts` or `error: true`. An implementation passes when it reads the log against the course and its attempts, in the specification's order and with every field they have, equal `attempts`, or when it refuses a log marked `error`. Numbers compare as numbers.

## `render/<case>/`

`case.json` has `about`, `body`, the body's file, and either `html`, the file of the HTML it renders to, or `error`: `"compile"` for a body that does not compile, or `"render"` for one that compiles and throws when it is rendered.

An implementation passes when it compiles the body as the course format pins it, renders it with nothing answered and no components given to it, and gets the same HTML, or when it refuses the body at the step `error` names. The HTML is compared after removing anything a renderer adds of its own, such as React's `<link rel="preload">` for an image, and line breaks between two tags. `cargo test -p parameter-cli` runs these cases: it builds each body with the builder, which compiles MDX with Sätteri, and renders it with the toolkit `parameter check` uses. `PARAMETER_BLESS=1 cargo test -p parameter-cli render_cases` writes each `expected.html`, to be read against the specification before it is committed.

## Adding a case

A change to a specification comes with the cases that show it. Write the case by hand. For a valid course, `PARAMETER_BLESS=1 cargo test -p parameter-course --test conformance` writes its `expected.json`. Read what it wrote against the specification before committing it: a case written by the implementation only shows the implementation agrees with itself.

Not covered yet: components imported from a course's files, which the rendering cases leave out so that a case is one file. `parameter check`'s own tests cover those.
