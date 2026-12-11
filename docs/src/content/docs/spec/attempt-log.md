---
title: Attempt log 2
description: The specification of the attempt log - one JSON object per answered question, with its result - how it is read, and how a line is joined to the course as it is now.
---

The attempt log is the record of a learner's answers to one course: one line for each answered question. It is the learner's, and it is not part of the course. This is the specification of it, version 2. Any study tool can read a log any other wrote.

The log records what happened and nothing that is worked out from it. A memory, a due date, or whether a topic is learned is each tool's to work out by reading the log. So a log written by one scheduler can be read by another.

## The file

A log is a UTF-8 file of lines, each ending in a newline. Each line is one JSON object, an **attempt**. A missing file is an empty log. A tool appends a line when a question is answered, and does not change a line once it is written.

Where a log is kept is the tool's to choose. [Para](https://github.com/parameter-org/para), for one, keeps one per course, under the course's [source](/spec/course-format/#where-a-course-comes-from).

## An attempt

```
{"at":1710000000,"question":"fifth/a-fifth-up","score":1,"passed":true,"response":"660","duration":4.2}
{"at":1710000090,"question":"fifth/hear-the-fifth","score":0.5,"passed":false,"effort":"hard"}
```

| Field | Required | Is |
| --- | --- | --- |
| `at` | yes | When the question was answered: Unix time in whole seconds, a non-negative integer. |
| `question` | yes | The [question's name](/spec/course-format/#names) as it was then. |
| `score` | yes | The [result's](/spec/course-format/#6-results-and-grading) score: a number from 0 to 1. |
| `passed` | yes | Whether the score reached the question's pass mark when it was answered. It is kept, and not worked out again, so that a log means the same after an author changes a pass mark. |
| `response` | no | What the learner gave, as text. |
| `duration` | no | Seconds from the question being shown to the answer, a non-negative number, as the player measured it. |
| `effort` | no | `"hard"` or `"easy"`, when the player asked the learner how hard the answer felt. A question never reports it. |

A writer leaves out an optional field it has no value for. A reader ignores any field it does not know, so a later version can add fields without breaking a version 2 reader. A missing required field, a field of the wrong JSON type, a `score` outside 0 to 1, a negative `duration`, or an `effort` that is not `hard` or `easy` is an error that names the line.

Showing an answer without answering is not an attempt, and writes nothing. A `self` answer is written once the learner has judged it.

## Reading

1. When the file is not empty and does not end in a newline, its last line is a write that did not finish, and is dropped.
2. Empty lines are skipped.
3. Every other line must be an attempt, or the log is an error.

Attempts are in the order of `(at, position in the file)`: by time, and lines with the same time in the order they were written. So the order of lines with different times does not matter.

## Joining a line to the course

A log is read against the course as it is now, which may have changed since the line was written. Each line's `question` is joined to the questions it is about in the current course:

1. A question with that name is that question.
2. Otherwise, the line's **topic** is the longest start of the name, ending just before a `/`, that is the name of a topic of the course or a name in the course's [history](/spec/course-format/#9-history-parameterlock). The rest of the name is the question's name under its topic.
3. The topic is [followed](/spec/course-format/#following-a-name) to the topics it stands for now. For each of them, the line is joined to the question with the same name under it, or, when there is none, to its first question in [question order](/spec/course-format/#order).
4. A line that reaches no topic is not joined, and takes no part in what the tool works out. It stays in the file. A course that dropped a topic still loads.

A line joined to several topics, after a split, counts once for each. Nothing beside the log records how a line was joined: the name and the course's history are enough.

## For a memory model

A line is one review of one card, in the sense memory models use: the card is the topic the line is joined to, and `at` is the time of the review. A memory model needs a grade, and makes one from the result: Para's scheduler, for one, reads a line that did not pass as a lapse, and one that passed as a recall, made harder or easier by `effort`, as [its scheduling page](https://github.com/parameter-org/para/blob/main/docs/scheduling.md) says says. Another may use the score or the duration as well. Grouped by topic, and graded that way, a log can be handed to an FSRS optimizer to fit the model to the learner.

## Versions

This is Attempt log 2. Version 1 recorded a `rating` from 1 to 4, which was a memory model's grade. Version 2 records the result, and leaves grading to the reader. With Course format 7, a line is no longer joined through a topic's `aliases`, which format 6 does not have. Adding an optional field is a change within version 2, since readers ignore fields they do not know. Changing or removing a field is version 3.
