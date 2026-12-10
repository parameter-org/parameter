---
title: Attempt log
description: The private log. One JSON object per rated try.
---

The attempt log is a file named `attempts.jsonl`. It is the learner's, and it is not part of the course. A course folder is only source.

The desktop app keeps one log per course in its own data folder. Deleting or replacing the course folder does not touch the log.

[Using the app](/app/using/#where-progress-is-kept) says where each course's log is.

The library itself takes the path of the log as an argument and does not choose one.

A missing file is an empty log. The app creates the file when it appends the first line.

## A line

A writer writes one JSON object per line, and ends every line with a newline. The object has exactly these fields:

| Field | Meaning |
| --- | --- |
| `at` | Unix time in seconds, a non-negative integer. |
| `question` | The question's [name](/course/layout/#names): its topic's name, then its path under the topic. |
| `rating` | `1`, `2`, `3`, or `4`. |

```
{"at":1710000000,"question":"fifth/a-fifth-up","rating":3}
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

The reader uses these field names and ignores extra JSON fields. A missing field, a value of the wrong JSON type, or a rating outside 1 through 4 is an error that names the line.

## Reading

The reader drops a trailing partial line. If the file is non-empty and does not end in a newline, the last line is not an attempt. Empty lines are skipped. Every remaining line must parse.

[Replay](/reference/scheduling/#replay) sorts the parsed attempts by `(at, position in the file)`. Equal timestamps keep the order they were read. After that sort, an `at` later than the app's clock is an error.

Shuffling lines that have distinct timestamps does not change the memory or the next question.

## Joining a line to the course

The log is read against the course as it is now. Each line's `question` is joined to a current question in this order:

1. A question with that name is that question.
2. Otherwise the topic is the longest start of the path, ending at a `/`, that is a topic's name or one of a topic's `aliases`. If that topic has a question at the rest of the path, the line is that question.
3. Otherwise, if a topic was found, the line credits the topic. The question is gone, and the topic is still the thing the attempt was evidence about.
4. Otherwise the line takes no part in replay. It stays in the file. A topic that was deleted does not stop the course from loading.

Nothing next to the log records how an old line was joined. The path and the course's `aliases` are enough, so there is no private file to keep in step with the course.

## What a line does

The log is the only learner record. Memory is rebuilt by replaying it. Nothing in the course folder stores a memory, a last review, whether a topic is learned, or when it is due.

A reveal is not a line. The app writes a line only for a rated try, and it writes the line the [app](/reference/app/#grading) page describes.
