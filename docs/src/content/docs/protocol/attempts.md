---
title: Attempts
description: The private log. One JSON object per scored try.
---

The attempt log is a file named `attempts.jsonl`. It is the learner's, and it is not part of the course. A course folder is only source.

The desktop app keeps one log per course in its own data folder, under a name made from where the course is. Deleting or replacing the course folder does not touch the log. The library can also be told to keep the log at `.anneal/attempts.jsonl` inside the course folder, which is what its tests and the command-line tools do. A log found there is copied to the app's folder the first time the app opens that course.

A missing file is an empty log. The app creates the file when it appends the first line.

## A line

A writer writes one JSON object per line, and ends every line with a newline. The object has exactly these fields:

| Field | Meaning |
| --- | --- |
| `at` | Unix time in seconds, a non-negative integer. |
| `question` | The question path, `topic/stem`. |
| `score` | A finite number in `[-1, 1]`, and not 0. |

```
{"at":1710000000,"question":"intervals/perfect-fifth/hz-to-fifth","score":1.0}
```

The sign of `score` is pass or fail by that question's own check. The absolute value is how much evidence the try carries. The retention target is not on the line. The topic name, the lesson, the edges, and the check are not on the line.

The reference reader uses these field names. It ignores extra JSON fields. A missing field, or a value of the wrong JSON type, is an error on that line. A conforming writer does not rely on extra fields. A writer does not emit a score of 0, a non-finite score, or a score outside `[-1, 1]`.

## Reading

The reader drops a trailing partial line. If the file is non-empty and does not end in a newline, the last line is not an attempt. Empty lines are skipped. Every remaining line must parse.

Decoding a line does not check the score. Replay sorts the parsed attempts by `(at, position in the file)`. Equal timestamps keep the order they were read. After that sort, an `at` later than the app's clock is an error, and a score that is non-finite, outside `[-1, 1]`, or smaller in absolute value than `1e-6` is an error.

Shuffling lines that have distinct timestamps does not change the memory or the next question.

## Joining a line to the course

The log is read against the course as it is now. Each line's `question` is joined to a current question in this order:

1. A question at that path is that question.
2. Otherwise the part before the last `/` names a topic. If no topic has that name, a topic that lists it in `aliases` is the topic. If that topic has a question with the same stem, the line is that question.
3. Otherwise, if the topic exists, the line credits the topic. The question file is gone, and the topic is still the thing the attempt was evidence about.
4. Otherwise the line takes no part in replay. It stays in the file. A topic that was deleted does not stop the course from loading.

Nothing next to the log records how an old line was joined. The path and the course's `aliases` are enough, so there is no private file to keep in step with the course.

## What a line does

The log is the only learner record. Memory is rebuilt by replaying it. Nothing in the course folder stores strength, last practice, mastery, or due.

A reveal is not a line. The app writes a line only for a scored try, and it writes the line the [app](/protocol/app/) page describes.
