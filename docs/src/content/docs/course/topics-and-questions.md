---
title: Topics and questions
description: The header of a topic file and of a question file, the four ways a question is graded, and how a typed answer is compared.
---

A topic is a folder that holds `topic.mdx`, and a question is a folder that holds `question.mdx`. [Layout and names](/course/layout/) says where they go. Each of the two files has two parts.

The **header** is TOML between two lines of `+++`. It holds everything a study tool needs: the edges of the graph, and how a question is graded. `parameter-course` reads headers and never runs course code.

The **body** is everything after the header. It is [MDX](https://mdxjs.com): Markdown that can also import and use [components](/course/components/). The app builds it and shows it.

That split is what lets a course teach anything and still be scheduled the same way as every other course. A lesson can draw whatever it likes. What it requires, what it practices, and what counts as a correct answer are data.

## What a body can hold

A body is Markdown as GitHub writes it: headings, lists, emphasis, code, images, tables, struck-through text, task lists, and footnotes. On top of that it can import and use components, which is what makes it MDX.

```mdx
| Interval | Ratio |
| --- | --- |
| Octave | 2 : 1 |
| Perfect fifth | 3 : 2 |

Read more about [just intonation](https://en.wikipedia.org/wiki/Just_intonation).
```

A link leads to the web, and the app opens it in the browser. A link cannot lead to another lesson or to a file of the course, and one that does is an error. The app decides what is shown next, so a lesson has no page to send the learner to. A file a lesson uses is shown as an image or [imported](/course/components/).

## Topic file

```mdx
+++
title = "One-step equations"
aliases = ["one-step"]
requires = ["foundations/equality", "foundations/integers"]
practice = ["foundations/equality"]
+++

One operation stands between you and x. Undo it on both sides.
```

Every key is optional, and an unknown key is an error. A topic with no prerequisites and the default title can leave the header out and start with the lesson.

| Key | Value |
| --- | --- |
| `title` | What the learner sees. When it is omitted or blank, the title is the topic's [name](/course/layout/#names). |
| `aliases` | Names this topic used to have. An alias is not the topic's own name and is not listed twice. An alias that is the name of a topic, or that two topics both list, is an error. An alias is only for the log. Other files use the current name. |
| `requires` | Names of the topics that must all have been learned before this one is taught. No name twice. |
| `practice` | Names of earlier topics that answering a question here exercises. No name twice. |

The body is the lesson. The app shows it the first time the topic comes up, before the first question, and the learner can open it again from any of the topic's questions. A topic with an empty body is a warning.

## The two edges

```
equality ──── requires ───▶ one-step        one-step is not taught until equality is learned
equality ◀─── practice ──── one-step        a recall on one-step is also a review of equality
```

**`requires` is a gate.** A topic is not taught until every topic it requires is learned. That is all it does. It gives no credit to anything.

**`practice` is a review.** A recall on this topic is also a review of each topic it names. The earlier topic gets an ordinary review at that moment, as if it had been asked and answered. So name a topic here only when every question of this topic really does exercise it. A topic that some questions touch and others do not is left out.

An edge is exactly what it says. It does not carry on through another edge: if this topic practices `equality`, and `equality` practices `integers`, a recall here reviews `equality` and not `integers`. Name both when both are exercised.

A practice edge normally follows the prerequisites: the earlier topic is a prerequisite, or a prerequisite of one. That is not required. The validator warns when it is not so, because the scheduler may then give this topic before the earlier one has been taught, and the edge does nothing until it has.

Neither kind of edge may form a cycle, name a topic that does not exist, or name the topic itself.

[Scheduling](/study/scheduling/) says exactly what each edge does to memory and to the order of questions, and why.

## Question file

`question.mdx`, in a folder of its own inside the topic:

```mdx
+++
[check]
kind = "exact"
accept = ["660", "660 Hz"]
+++

A note is 440 Hz. What frequency is a perfect fifth higher?
```

The header is required and holds one table, `[check]`. The body is the prompt, and is required. An unknown key is an error.

| `kind` | Fields | What happens | Rating |
| --- | --- | --- | --- |
| `exact` | `accept`, a non-empty list | The app shows a text field and compares the reply with each accepted string. | Good for a match, Again otherwise. |
| `choice` | `choices`, two or more with none repeated, and `answer`, one of them as written | The app shows one button per choice. | Good for the answer, Again otherwise. |
| `self` | `criterion`, non-empty text | The person writes an answer, sees the criterion, and rates their answer against it. | The one the person picks, of the four. |
| `custom` | none | A [component](/course/components/#the-parameter-module) in the body takes the answer and reports the rating. | The one the component reports. |

The table is closed. A field that belongs to another kind is an error, and the message names the question, the kind, and the field.

Every answer ends as one of the four FSRS ratings: Again, Hard, Good, or Easy. Again is a miss and the other three are a recall. The app can tell a right answer from a wrong one and nothing finer, so `exact` and `choice` give only Good and Again. The scheduler sees the rating and nothing else about the question.

The answer key for `exact` and `choice` is in the header, so the app grades them and the key is not sent to the screen before the answer. The learner can ask to see the answer, or the criterion, without answering. That writes nothing to the log. It is not offered on a `custom` question, where the component holds its own answer.

A `custom` question whose body neither imports nor defines a component is an error, because nothing in it could report a rating.

## How a typed answer is compared

For `exact` and `choice`, both strings are put through the same steps before they are compared:

1. Every whitespace character is removed.
2. Letters become lowercase.
3. `−`, `–`, and `—` become `-`. `×` becomes `*`. `÷` becomes `/`.
4. Trailing `.` characters are removed.

An empty string matches nothing. If the strings still differ and the accepted string contains `=`, the reply may match the part after the first `=`. So `accept = ["x = 4"]` takes `x=4`, `X = 4.`, and `4`.

Nothing else is done: `0.5` and `1/2` are different answers, and so are `4` and `4.0`. List every form that should count.

## How many questions

A topic needs at least one question, and is better with three or more. A topic is learned after three counted successes, and a repeat of one question counts only when every other question of the topic has already been answered right. With three questions, learning a topic takes three different ones.

Make the questions of a topic test the same thing. The scheduler keeps one memory per topic and treats its questions as interchangeable, and it cannot check that they are. A question that tests something else belongs in another topic.
