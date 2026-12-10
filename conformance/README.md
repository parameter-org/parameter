# Conformance

Cases that check an implementation against the specifications in `docs/src/content/docs/spec/`: Course format 4, Player API 1, and Attempt log 1. Every case is data, so an implementation in any language can run them. `parameter-course`, `parameter-compiler`, and `parameter-study` run them all in `cargo test`.

```
course/valid/<case>/      a course that is valid
course/invalid/<case>/    a course with one mistake
grading.json              checks, answers, and the outcome each answer earns
log/<case>/               a course and a log, and the log once read and joined
```

## `course/valid/<case>/`

| File | Is |
| --- | --- |
| `case.json` | `about`, what the case shows, and `course`, the course's folder inside the case. |
| `course.json` | The course's description, as Player API 1 specifies it. |

An implementation passes when it loads the course with no error, and its description of the course equals `course.json` as JSON. Warnings are allowed.

## `course/invalid/<case>/`

`case.json` has `about`, `course`, and `error_in`: a list of course paths. An implementation passes when it refuses the course and reports an error in one of the paths. More than one path is listed where the specification leaves the choice open, as with a cycle, which could be reported at either topic.

## `grading.json`

A list. Each entry has `about`, a `check` in the shape `course.json` uses, an `answer` with any of `text`, `choice`, and `rating`, and `outcome`:

| `outcome` | Means |
| --- | --- |
| `1` to `4` | The answer earns that outcome. |
| `null` | The answer is accepted and has no outcome yet: a `self` answer before the learner rates it. |
| `"error"` | The answer is not an answer, such as empty text. |

## `log/<case>/`

`case.json` has `about`, `course`, `log`, the log's file, and either `attempts` or `error: true`. An implementation passes when it reads the log against the course and its attempts, in the specification's order, equal `attempts`, or when it refuses a log marked `error`.

## Adding a case

A change to a specification comes with the cases that show it. Write the case by hand. For a valid course, `PARAMETER_BLESS=1 cargo test -p parameter-compiler --test conformance` writes its `course.json`. Read what it wrote against the specification before committing it: a case written by the implementation only shows the implementation agrees with itself.

Not covered yet: errors that only building or rendering a course finds, such as a body that does not compile or that throws. `parameter check`'s own tests cover those.
