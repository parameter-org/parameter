---
title: Using the app
description: Choosing a course, the keys, what the topic labels mean, where progress is kept, and how to set the retention target.
---

## Start it

From the root of this repository:

```
npm install
npm run tauri dev
```

The app starts by asking for a course: one of the two that ship with it, or any folder, with **Open a course folder…**. It remembers the last one and opens it next time. **Courses** goes back to the list.

A course with a problem does not open. The app lists what is wrong and where. [Checking a course](/course/checking/) says what each message means.

## A session

A session is a column of cards that scrolls like any page: a lesson, then its question, then the verdict, and the next piece below. A new topic starts with its lesson. A review goes straight to a question.

The app chooses what comes next. It finishes a topic you have started, teaches a new one when its prerequisites are learned, and brings back a learned topic when you are about to forget it. [Scheduling](/study/scheduling/) has the rule.

When nothing is ready to teach and nothing is due, the session is empty. Come back later.

## Keys

| Key | Does |
| --- | --- |
| Enter | Moves on from a lesson or a verdict. Checks a typed answer. |
| 1 to 9 | Picks the choice in that place. A choice that is one letter, such as `G`, also answers to that letter. |
| 1, 2, 3, 4 | Rates your own answer: Again, Hard, Good, Easy. |
| Cmd or Ctrl with Enter | Submits a written answer you will rate yourself, where Enter alone starts a new line. |
| Cmd or Ctrl with L | Opens or closes the lesson above a question. |

Arrow keys, Space, and the trackpad scroll, as they do on any page. A component in a course can take keys for itself while its card is the current one.

## The four ratings

| Rating | Meaning |
| --- | --- |
| Again | A miss. The answer was wrong, or would not come. |
| Hard | Recalled, with difficulty. |
| Good | Recalled. |
| Easy | Recalled with no effort. |

A typed answer or a choice is rated for you: Good when right, Again when wrong. You pick the rating yourself on a question you grade against a criterion.

## Topic labels

| Label | Meaning |
| --- | --- |
| `locked` | Not started, and something it requires is not learned. |
| `new` | Not started, and ready to be taught. |
| `learning` | Started, and not learned yet. A topic is learned after three right answers. |
| `retained` | Learned, and not due. |
| `due` | Learned, and your chance of recalling it has fallen to the target. |

A label is worked out for display each time. It is not stored.

## Retention

The target is how likely you should be to recall a topic at the moment it comes back. The default is `0.9`. A higher target means more reviews and less forgetting.

Set your own in `config.toml` in the app's config folder:

```toml
retention = 0.9
```

| System | Config folder |
| --- | --- |
| macOS | `~/Library/Application Support/app.parameter.desktop/` |
| Linux | `~/.config/app.parameter.desktop/` |
| Windows | `%APPDATA%\app.parameter.desktop\` |

The target must be from `0.5` through `0.99`. `retention` is the only key. A missing file leaves the default. A file with another key, or a target outside the range, stops a course from opening, and the app says why.

The target belongs to you, not to a course. Changing it changes when a topic is due and nothing about what you remember, so it can be changed at any time.

## Where progress is kept

Progress is one file per course, `attempts.jsonl`, in the app's data folder and not in the course folder. Deleting or replacing a course folder does not touch it.

| System | Data folder |
| --- | --- |
| macOS | `~/Library/Application Support/app.parameter.desktop/` |
| Linux | `~/.local/share/app.parameter.desktop/` |
| Windows | `%APPDATA%\app.parameter.desktop\` |

Inside it:

| Path | Holds |
| --- | --- |
| `progress/courses/<id>/attempts.jsonl` | Progress for a course that sets `id` in `course.toml`. It follows the course wherever its folder is. |
| `progress/folders/<a hash of the path>/attempts.jsonl` | Progress for a course with no `id`. Moving the folder starts it over. |
| `state.toml` | The course that was open last. |

To start a course over, close the app and delete that course's `attempts.jsonl`. To move progress to another machine, copy it. To back it up, copy it. The file is plain text, described on [Attempt log](/study/attempts/).
