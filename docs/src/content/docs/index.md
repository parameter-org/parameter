---
title: Anneal
description: A desktop tutor that reads a course folder, asks the next question, and spaces the reviews.
---

Anneal is a desktop app that teaches from a course folder. It shows a lesson, asks a question, and brings each topic back just before it would be forgotten.

Three things make it up:

- **A course** is a folder of MDX files. Each topic has a lesson and some questions. A short header on each file says what the topic requires and how a question is graded. The rest of the file can show anything a React component can draw.
- **A log** is one private file per course, with one line per rated answer. It is the only record of the learner.
- **The app** replays the log against the course and chooses the next question. Memory is [FSRS](https://github.com/open-spaced-repetition/fsrs-rs). The app stores no due date and no completion flag: it works them out from the log each time.

## Where to go

| You want to | Read |
| --- | --- |
| Write a course for the first time | [Your first course](/start/first-course/) |
| Know where a file goes and what it is called | [Layout and names](/course/layout/) |
| Know what a header may hold, and how an answer is graded | [Topics and questions](/course/topics-and-questions/) |
| Draw or ask something Markdown cannot | [Components and media](/course/components/) |
| Find out why a course will not open | [Checking a course](/course/checking/) |
| Study with the app, move your progress, or change how often it reviews | [Using the app](/app/using/) |
| Know why a question was chosen | [Scheduling](/reference/scheduling/) |
| Read or write the log | [Attempt log](/reference/attempts/) |
| Know how a course becomes what is on screen | [Builder](/reference/builder/) |
| Work on the app itself | [App](/reference/app/) |
| Know what is missing | [Limits and what is next](/reference/limits/) |

## One place for each rule

Each rule is on one page, and other pages link to it. The header fields are on [Topics and questions](/course/topics-and-questions/). How memory is replayed and how the next question is chosen are on [Scheduling](/reference/scheduling/). The log's format is on [Attempt log](/reference/attempts/).

Those three, with [Layout and names](/course/layout/) and the grading rules on [App](/reference/app/#grading), are what a second app would have to match. Given the same folder, the same log, the same clock, and the same retention target, it would return the same memory and the same next question. The Rust library `crates/anneal-core` is the reference for all of them.
