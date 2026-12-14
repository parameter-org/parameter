---
title: Writing a good course
description: Advice for authors - how to cut topics, how many questions to write, which check to use and where to set the pass mark, when to use requires, and how to name and number folders.
---

[The course format](/spec/course/) says what a course can be. This page is about what makes one good. None of it is a rule a tool checks.

## One topic, one idea

A topic is the unit a learner's memory is kept for. A player remembers how well the learner knows the topic, not each question. So a topic should be one idea that a learner either has or does not: "a perfect fifth is 3 : 2", not "intervals".

When you want to group a few questions apart from the rest of a topic, that is usually two topics. Groups of topics are folders, and nest as deep as you like.

## Questions that test the same thing

The questions of a topic are different ways of asking about the same idea, and a player treats them as interchangeable. Nothing can check that they are. A topic whose fourth question tests something the first three do not can be "learned" without the fourth idea ever being tested. Move such a question to a topic of its own.

Write three or more questions for a topic. Parameter's app counts a topic learned after three right answers, and a repeat of one question counts only once every other question has been answered right. With three questions, a learner answers all three.

Vary them: a typed answer, a choice, a component. A learner who has only seen one form of a question may have learned the form.

## How to ask

| Use | When |
| --- | --- |
| `<Input>` | There is one answer, written a few ways. List each way in `answer`: case and extra spaces do not matter, but `x = 4`, `x=4`, and `4` are different answers, and so are `0.5` and `1/2`. Typing an answer makes a learner recall it, which teaches more than recognising it. |
| `<Choice>` | The wrong options teach something. Make each wrong option a mistake learners really make. |
| a component | The question needs more: listening, dragging, drawing, a simulation. A component can give partial credit: a score of 0.75 for three of four right. |

Once a question is answered, the player shows the right answer beside the learner's. Seeing it is most of what makes a wrong answer worth having.

## Where to set the pass mark

Every answer gets a score from 0 to 1, and passes when it reaches the question's `pass` mark, which is full marks unless you say otherwise. Whether it passed is what decides if a learner has the idea. A `<Choice>` or an `<Input>` is right or wrong, so it passes only with full marks, and `parameter check` refuses a `pass` on one. For a component that gives partial credit, set `pass` to the score that means "they have it", in the question's header:

```mdx
+++
pass = 0.75
+++

import Forces from "./Forces.tsx"

Draw every force on the block.

<Forces />
```

A choice can be passed by guessing: one in three, with three options. Prefer more options, or a typed answer, when that matters.

## Prerequisites

Use **`requires`** for what a learner needs first, and nothing else. Each unneeded edge delays a topic for no reason, and a player cannot find out that an edge was unneeded, because it never shows the later topic first.

`requires` is the only edge. A topic's name is enough to point at, and the folders say the rest.

## Numbers, drafts, and moving things

Folders are in the order a file browser shows them, so number them to choose it: `1-octave`, `2-fifth`, and later `10-chords`, which comes after `9`. Renumbering never renames a topic, so it never costs a learner their progress.

Start a folder's name with `_` to keep a draft out of the course while you write it.

A topic's name is its path, so moving or renaming its folder changes its name. Reorganise freely, then run [`parameter lock`](/course/cli/#parameter-lock): it records where each topic went, so learners keep their progress, and updates every `requires` that pointed at an old name. Splitting a topic in two or merging two into one works the same way, and it asks when it cannot tell which you did. A renamed question needs nothing: its topic keeps everything learned.

## Lessons

A lesson is shown the first time its topic comes up, before the first question. Show a worked example before asking for an answer. Keep it to what the questions need.

A lesson or a prompt is Markdown, with a few extras worth knowing:

```mdx
> [!TIP]
> A callout: `NOTE`, `TIP`, `IMPORTANT`, `WARNING`, or `CAUTION`.

Octave
: A term and its definition, for a glossary.

Water is H~2~O, and the area is $\pi r^2$.

$$
x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}
$$
```

Maths is TeX, as in LaTeX, and `parameter check` says when it cannot read it. Write a dollar sign that is not maths as `\$`. [The course format](/spec/course/#the-body) lists everything a body may hold.
