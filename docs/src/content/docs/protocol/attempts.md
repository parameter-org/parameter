---
title: Attempts
description: The private log. One JSON object per rated try.
---

The attempt log is a file named `attempts.jsonl`. It is the learner's, and it is not part of the course. A course folder is only source.

The desktop app keeps one log per course in its own data folder. Deleting or replacing the course folder does not touch the log.

A course that sets `id` in `course.toml` keeps its log under that name, at `progress/courses/<id>/attempts.jsonl`. The folder can move, or be cloned again somewhere else, and the progress is still found. A course with no `id` is known only by where its folder is, at `progress/folders/<a hash of the path>/attempts.jsonl`, so moving the folder starts it over.

The library itself takes the path of the log as an argument and does not choose one.

A missing file is an empty log. The app creates the file when it appends the first line.

## A line

A writer writes one JSON object per line, and ends every line with a newline. The object has exactly these fields:

| Field | Meaning |
| --- | --- |
| `at` | Unix time in seconds, a non-negative integer. |
| `question` | The question path, `topic/stem`. |
| `rating` | `1`, `2`, `3`, or `4`. |

```
{"at":1710000000,"question":"intervals/perfect-fifth/hz-to-fifth","rating":3}
```

The rating is the FSRS rating, with FSRS's numbers:

| Rating | Name | Meaning |
| --- | --- | --- |
| `1` | Again | A miss. The answer was wrong, or was not recalled. |
| `2` | Hard | Recalled, with difficulty. |
| `3` | Good | Recalled. |
| `4` | Easy | Recalled with no effort. |

A line is one review of one card, in the sense the FSRS tools use: the card is the topic the question belongs to, `at` is the time of the review, and `rating` is the grade. A log can be handed to an FSRS optimizer to fit the model to the person, by grouping its lines by topic.

The retention target is not on the line. The topic name, the lesson, the edges, and the check are not on the line.

The reader uses these field names and ignores extra JSON fields. A missing field, or a value of the wrong JSON type, is an error on that line. A rating outside 1 through 4 is an error.

A line with no `rating`, or with a rating that is not one of the four, is an error that names the line.

## Reading

The reader drops a trailing partial line. If the file is non-empty and does not end in a newline, the last line is not an attempt. Empty lines are skipped. Every remaining line must parse.

Replay sorts the parsed attempts by `(at, position in the file)`. Equal timestamps keep the order they were read. After that sort, an `at` later than the app's clock is an error.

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

A reveal is not a line. The app writes a line only for a rated try, and it writes the line the [app](/protocol/app/) page describes.
