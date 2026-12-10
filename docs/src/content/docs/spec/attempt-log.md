---
title: Attempt log 1
description: The specification of the attempt log - one JSON object per answered question - how it is read, and how a line is joined to the course as it is now.
---

The attempt log is the record of a learner's answers to one course: one line for each answered question. It is the learner's, and it is not part of the course. This is the specification of it, version 1. Any study tool can read a log any other wrote.

The log records what happened and nothing that is worked out from it. A memory, a due date, or whether a topic is learned is each tool's to work out by reading the log. So a log written by one scheduler can be read by another.

## The file

A log is a UTF-8 file of lines, each ending in a newline. Each line is one JSON object, an **attempt**. A missing file is an empty log. A tool appends a line when a question is answered, and does not change a line once it is written.

Where a log is kept is the tool's to choose. The Parameter app keeps one per course, under the course's name: see [Using the app](/study/using/#where-progress-is-kept).

## An attempt

```
{"at":1710000000,"question":"fifth/a-fifth-up","rating":3}
```

| Field | Is |
| --- | --- |
| `at` | When the question was answered: Unix time in whole seconds, a non-negative integer. |
| `question` | The [question's name](/spec/course-format/#names) as it was then. |
| `rating` | The [outcome](/spec/course-format/#6-outcomes-and-grading): `1`, `2`, `3`, or `4`. |

A writer writes these three fields. A reader ignores any other field, so a later version can add fields without breaking a version 1 reader. A missing field, a field of the wrong JSON type, or a `rating` outside 1 through 4 is an error that names the line.

Showing an answer without answering is not an attempt, and writes nothing.

## Reading

1. When the file is not empty and does not end in a newline, its last line is a write that did not finish, and is dropped.
2. Empty lines are skipped.
3. Every other line must be an attempt, or the log is an error.

Attempts are in the order of `(at, position in the file)`: by time, and lines with the same time in the order they were written. So the order of lines with different times does not matter.

## Joining a line to the course

A log is read against the course as it is now, which may have changed since the line was written. Each line's `question` is joined to a question of the current course:

1. A question with that name is that question.
2. Otherwise, the line's **topic** is the longest start of the name, ending just before a `/`, that is the name of a topic or one of a topic's `aliases`. If that topic has a question whose name is the topic's current name, `/`, and the rest of the line's name, the line is that question.
3. Otherwise, if a topic was found, the line is joined to that topic's first question, in [question order](/spec/course-format/#order). The question is gone, and the answer still counts for the topic it was about.
4. Otherwise the line is not joined, and takes no part in what the tool works out. It stays in the file. A course that dropped a topic still loads.

Nothing beside the log records how a line was joined. The name and the course's `aliases` are enough.

## For a memory model

A line is one review of one card, in the sense memory models use: the card is the topic the line is joined to, `at` is the time of the review, and `rating` is the grade. So a log, grouped by topic, can be handed to an FSRS optimizer to fit the model to the learner.

## Versions

This is Attempt log 1. Adding an optional field is a change within version 1, since readers ignore fields they do not know. Changing or removing a field is version 2.
