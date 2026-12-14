---
title: Log
description: The specification of the log - every answer a learner has given and every lesson they were shown, in every course, as a folder of JSONL files that every player shares - and how it is written, merged, and joined to a course.
---

The **log** is what a learner has done, in every course: every answer they gave, and every lesson they were shown. It is the learner's, kept apart from the courses, and shared by every player they use: a player reads it to know what the learner knows, and adds to it as they study. So a learner who moves to another player, or another device, keeps everything they have learned.

The log names what was shown, and never copies it. A line says which course, which version of it, and which question or topic, and may give a hash of the file, so what the learner saw can always be found in the course.

The log records what happened and nothing worked out from it. A memory, a due date, or whether a topic is learned is each player's to work out by reading the log, so a log written by one scheduler can be read by another.

## Where it is

A person has one log on each device, in a folder:

1. `PARAMETER_LOG`, when it is set, is the folder.
2. Otherwise, the `log` key of the config file, when it is there. A leading `~/` is the user's home folder.
3. Otherwise, `log/` in Parameter's data folder.

Each kind of file is where the platform keeps that kind: on Linux, by the [XDG Base Directory specification](https://specifications.freedesktop.org/basedir-spec/latest/), and on macOS and Windows, by their own conventions.

| | macOS | Linux | Windows |
| --- | --- | --- | --- |
| The log | `~/Library/Application Support/Parameter/log/` | `$XDG_DATA_HOME/parameter/log/`, usually `~/.local/share/parameter/log/` | `%LOCALAPPDATA%\Parameter\log\` |
| The config file, `config.toml` | `~/Library/Application Support/Parameter/` | `$XDG_CONFIG_HOME/parameter/`, usually `~/.config/parameter/` | `%APPDATA%\Parameter\` |
| The device's id, `device` | `~/Library/Application Support/Parameter/` | `$XDG_STATE_HOME/parameter/`, usually `~/.local/state/parameter/` | `%LOCALAPPDATA%\Parameter\` |

On Windows the log and the device's id are local, so they do not roam between machines with a user's profile; the config file roams. `PARAMETER_HOME`, when it is set, is one folder that holds all three, as a test or a portable setup uses.

Every player on a device uses that folder, so they share one log. To keep a log on several devices, a learner puts the folder where a sync tool keeps it, such as Dropbox, iCloud Drive, or a Git repository, and says so in the config file:

```toml
log = "~/Dropbox/parameter/log"
```

A player may offer to do that for them. The device's id is a random [UUID](https://www.rfc-editor.org/rfc/rfc9562) (version 4), written in lowercase with hyphens, made the first time a player needs it. It is kept apart from the log, which may be synced, so each device keeps its own. A `device` file that does not hold one is given a new one.

**A sandboxed player**, such as one from the Mac App Store or on iOS, cannot reach these folders on its own. It asks the learner to choose the log's folder once, keeps the permission to it, and uses that folder; it does not start a log of its own in its container without saying so, since the learner's answers would then be kept from every other player.

## The files

The log is every file in the folder whose name ends in `.jsonl`. Files in folders inside it, and files with other names, are not part of it. A file is UTF-8 text of lines, each ending in a newline, and each line is one JSON object, whose `kind` says what it is: an [answer](#an-answer), a [lesson](#a-lesson), or a [retraction](#taking-a-line-back).

**Each writer adds to a file of its own.** A writer is one player, running once on one device. When it starts, it names a new file:

```
<device>-<file>.jsonl
5f0c6b1e-3d2a-4c8e-9b7a-1e2d3c4b5a69-019b3e2a-8c4d-7f61-9a2b-3c4d5e6f7a8b.jsonl
```

`<device>` is the device's id, and `<file>` is a new [UUIDv7](https://www.rfc-editor.org/rfc/rfc9562#name-uuid-version-7), made when the file is started, so it says when, and two writers never name the same file. A writer that is still running when the UTC month changes starts a new file. So no two writers ever add to one file, nothing is locked, and a file started in an earlier month than now never changes again. A sync tool only ever copies whole files from one device to another. A reader does not read anything from a file's name: the log is every `.jsonl` file in the folder, whatever it is called.

A writer adds a whole line, ending in a newline, and makes sure it is on disk before it says the line was recorded. It never changes or removes a line. A player that has only a few lines to write, such as a quiz on a website, may start a new file for each sitting.

## An answer

```
{"kind":"answer","id":"019b3e2a-8c4d-7f61-9a2b-3c4d5e6f7a8b","at":1765400000,"course":"github.com/parameter-org/parameter/examples/intervals","version":"v0.1.0","hash":"5f1c2a9b03d4e7a6","question":"fifth/a-fifth-up","score":1,"passed":true,"response":"660","duration":4.2,"player":"para"}
```

| Field | Required | Is |
| --- | --- | --- |
| `kind` | yes | `"answer"`. |
| `id` | yes | Unique to this line. A writer gives each a [UUIDv7](https://www.rfc-editor.org/rfc/rfc9562#name-uuid-version-7), which sorts by time. A reader takes any string that is not empty. |
| `at` | yes | When the question was answered: Unix time in whole seconds, a non-negative integer. |
| `course` | yes | The course, by its [source](/spec/course/#where-a-course-comes-from), which is what identifies a course. |
| `version` | no | The version of the course it was answered in: a tag, or a commit. |
| `hash` | no | The question's file as it was shown: the first 16 hexadecimal digits, in lowercase, of the SHA-256 of its bytes. With `version`, it says exactly what the learner saw, even of a course that is not in Git or was edited. |
| `question` | yes | The [question's name](/spec/course/#names) as it was then. |
| `score` | yes | The [result's](/spec/course/#6-results-and-grading) score: a number from 0 to 1. |
| `passed` | yes | Whether the score reached the question's pass mark when it was answered. It is kept, and not worked out again, so that an answer means the same after an author changes a pass mark. |
| `response` | no | What the learner gave, as text. |
| `duration` | no | Seconds from the question being shown to the answer, a non-negative number, as the player measured it. |
| `effort` | no | `"hard"` or `"easy"`, when the player asked the learner how hard the answer felt. A question never reports it. |
| `player` | no | The player that wrote it, by a short name of its own, such as `para`. |

A writer leaves out an optional field it has no value for. A reader ignores any field it does not know, so a later version can add fields without breaking an older reader.

Showing a question without answering it is not an answer, and writes nothing.

## A lesson

A lesson that was shown to the learner:

```
{"kind":"lesson","id":"019b3e29-…","at":1765399940,"course":"github.com/parameter-org/parameter/examples/intervals","version":"v0.1.0","hash":"a03b7d21c9e4f580","topic":"fifth","duration":58.3,"player":"para"}
```

| Field | Required | Is |
| --- | --- | --- |
| `kind` | yes | `"lesson"`. |
| `id`, `at`, `course`, `version`, `player` | as in an answer | `at` is when the lesson was shown. |
| `hash` | no | The topic's file as it was shown, hashed as in an answer. |
| `topic` | yes | The [topic's name](/spec/course/#names) as it was then. |
| `duration` | no | Seconds the lesson was on screen, a non-negative number. |

A player writes a lesson when the learner leaves it, so that it knows how long it was shown. Writing lessons is optional: a player that does not show lessons, or does not record them, writes none, and a player that reads the log works from answers alone when there are no lessons.

## Taking a line back

A **retraction** takes back an earlier line, such as an answer given by mistake:

```
{"kind":"retraction","id":"019b3e2b-…","at":1765400060,"retracts":"019b3e2a-8c4d-7f61-9a2b-3c4d5e6f7a8b","player":"para"}
```

It has `kind`, `"retraction"`, an `id`, an `at`, and `retracts`, the id of the line it takes back, and it may have a `player`. The line stays in its file, and every reader leaves it out. A retraction counts wherever it is, in any file, before or after the line. To remove a line from the files themselves, such as to erase a course's history, a learner rewrites the files with a tool of their own: the log is theirs.

## Reading

A reader reads every file of the log, and merges them:

1. A last line with no newline is still being written, or was cut short when a player stopped. It is not read. A file a crash cut short is never added to again.
2. Empty lines are skipped.
3. A line whose `kind` this reader does not know is from a later version, and is passed over without complaint.
4. A line that is not one of the kinds it says, such as one with no `kind`, a field missing, a `score` outside 0 to 1, a negative `duration`, or an `effort` that is not `hard` or `easy`, is skipped, and the rest of the log is read. A reader may report how many it skipped. One bad line never hides a learner's history.
5. Each line counts once: two lines with the same `id`, such as a file and a sync tool's copy of it, are one line.
6. A line a retraction names is left out.

Answers, and lessons, are in the order of `(at, id)`: by time, and lines from the same second by id.

**A player catches up before it chooses.** Another player, on this device or another, may have added lines since the log was read. Before a player chooses what to ask next, it reads what was added: it can remember how far it read each file, and read only the rest, since a file only grows. A file that got shorter, or went away, was rewritten by the learner, so the player reads the whole log again.

## Joining a line to the course

A course's answers are the ones whose `course` is its source. They are read against the course as it is now, which may have changed since they were given. Each answer's `question` is joined to the questions it is about in the current course:

1. A question with that name is that question.
2. Otherwise, the answer's **topic** is the longest start of the name, ending just before a `/`, that is the name of a topic of the course or a name in the course's [history](/spec/course/#9-history-parameterlock). The rest of the name is the question's name under its topic.
3. The topic is [followed](/spec/course/#following-a-name) to the topics it stands for now. For each of them, the answer is joined to the question with the same name under it, or, when there is none, to its first question in [question order](/spec/course/#order).
4. An answer that reaches no topic is not joined, and takes no part in what the player works out. It stays in the log.

A course's lessons are joined the same way, by their `topic`: a topic that is still there is itself, and otherwise it is followed through the history to the topics it stands for now. A lesson of a topic that is gone joins none. A course that dropped a topic still loads.

An answer joined to several topics, after a split, counts once for each. Nothing beside the log records how an answer was joined: the name and the course's history are enough.

## For a memory model

An answer is one review of one card, in the sense memory models use: the card is the topic the answer is joined to, and `at` is the time of the review. A memory model needs a grade, and makes one from the result: Para's scheduler, for one, reads an answer that did not pass as a lapse, and one that passed as a recall, made harder or easier by `effort`, as [its scheduling page](https://github.com/parameter-org/para/blob/main/docs/scheduling.md) says. Another may use the score or the duration as well. Grouped by topic, and graded that way, a course's answers can be handed to an FSRS optimizer to fit the model to the learner.

## Versions

Every specification here is part of one version of Parameter, written in the course's `parameter.toml`. [Versions](/spec/#versions) says what a version promises, and the [changelog](/spec/changelog/) what each one changed.

A log does not record a version. A reader ignores a field it does not know, so a field added in a later minor version is read by older players as if it were not there. An answer can say which version of its course it was given in, with `version`.
