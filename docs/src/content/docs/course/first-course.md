---
title: Your first course
description: Write a two-topic course, check it, and open it in the app.
---

This page builds a small course about percentages. It has two topics, four questions, and one component. It takes about ten minutes. It needs the `parameter` command and Node: see [Installing it](/course/cli/#installing-it).

A finished course to read alongside is `examples/intervals` in this repository.

## 1. Create it

```
parameter new percent --title "Percentages"
cd percent
parameter check
```

`parameter new` writes a small course that already passes every check, so `parameter check` prints that it checked it. Look around it:

```
percent/
  parameter.toml      the manifest: the course's title
  parameter.lock      the history of its topics' names, for when you move them
  src/                the course: topics, questions, components
  tsconfig.json       for an editor
  parameter.d.ts
  package.json        TypeScript, for checking components' types
```

`parameter.toml`:

```toml
[course]
title = "Percentages"
description = ""
format = 7
```

Nothing in it names the course: a course is known by where it comes from, its repository and folder once you publish it, so a copy or a fork needs no edit. `parameter.lock` is written by `parameter lock` and you never edit it. It matters once you move topics around: see [Writing a good course](/course/writing/#numbers-drafts-and-moving-things).

Now empty `src/`, and write this course in it instead:

```
src/
  01-percent-of/
    topic.mdx
    ten-percent/
      question.mdx
    a-quarter/
      question.mdx
  02-discount/
    topic.mdx
    explain/
      question.mdx
```

Two file names do the work. A folder that holds `topic.mdx` is a topic. A folder inside it that holds `question.mdx` is one of its questions. The folder names are yours.

The number in front of a folder orders it. It is not part of the topic's name: the two topics are `percent-of` and `discount`.

## 2. A topic

`src/01-percent-of/topic.mdx` is the lesson. The header between the `+++` lines is data. Everything after it is what the learner reads.

```mdx
+++
title = "A percent of a number"
+++

Percent means out of a hundred. To take 10% of a number, divide it by 10. To take 1%, divide it by 100.

Worked example: 10% of 80 is 8, so 30% of 80 is three of those, 24.
```

## 3. Two questions

A question is a folder inside the topic, holding `question.mdx`. The header says how the answer is checked, and the body is the prompt.

`ten-percent/question.mdx` takes a typed answer:

```mdx
+++
kind = "exact"
accept = ["6"]
+++

What is 10% of 60?
```

`a-quarter/question.mdx` shows one button per choice:

```mdx
+++
kind = "choice"
choices = ["20", "25", "40"]
answer = "25"
+++

What is 25% of 100?
```

## 4. A second topic that depends on the first

`src/02-discount/topic.mdx`:

```mdx
+++
title = "A discount"
requires = ["percent-of"]
+++

A discount is a percent taken off. Work out the percent of the price, then subtract it.

Worked example: 20% off 50 is 50 − 10, which is 40.
```

`requires` is the one edge between topics: `discount` is not taught until `percent-of` is learned.

`src/02-discount/explain/question.mdx` asks the learner to grade themself against a criterion:

```mdx
+++
kind = "self"
criterion = "Take the percent of the price, then subtract it from the price."
+++

In one sentence, how do you work out a price after a discount?
```

## 5. Check it

```
parameter check
```

It reads the headers and the graph, then builds and renders every lesson and question. A mistake is reported with the file it is in, and the line when it has one. [Checking a course](/course/checking/) lists what it can report.

It also warns that the course has changed since `parameter.lock` was written: the two starter topics are gone and yours are new. Record that:

```
parameter lock
```

It asks what became of each starter topic. Answer that it was removed. Without a terminal to ask in, say so directly: `parameter lock --removed getting-started --removed components`. From now on, when you move or rename a topic, `parameter lock` records where it went, so anyone learning the course keeps their progress.

## 6. Open it

```
npm run tauri dev
```

Choose **Open a course folder…** and pick `percent`. The app shows the first lesson, then its questions. A topic is learned after three right answers, and then `discount` is taught.

## 7. A question with a component

A question can be anything a React component can draw. A file that only one question uses goes in that question's folder.

```
src/02-discount/
  topic.mdx
  explain/
    question.mdx
  pick-the-price/
    question.mdx
    Pick.tsx
```

`pick-the-price/question.mdx`:

```mdx
+++
kind = "custom"
+++

import Pick from "./Pick.tsx"

A coat costs 80. It is 25% off. What do you pay?

<Pick options={["55", "60", "65"]} answer="60" />
```

`pick-the-price/Pick.tsx` reports the result with `submit`: a score of 1 for the right price and 0 for any other, and the price picked, for the record.

```tsx
import { useAttempt } from "parameter";

export default function Pick({ options, answer }: { options: string[]; answer: string }) {
  const { submit, done } = useAttempt();
  return (
    <p>
      {options.map((option) => (
        <button key={option} disabled={done} onClick={() => submit({ score: option === answer ? 1 : 0, response: option })}>
          {option}
        </button>
      ))}
    </p>
  );
}
```

Run `parameter check` again. In the app, choose **Courses** and open the folder again to see the change.

## 8. Build it

```
parameter build
```

This writes the course to `dist/`: a JavaScript module for every lesson, question, and component, and `course.json`, which describes the course. It is what a player other than this app would load. [Builder](/course/builder/#a-built-course) describes it.

## Next

- [Writing a good course](/course/writing/): how to cut topics, how many questions to write, and when to use each edge.
- [Course format 7](/spec/course-format/): every rule, header field, and error, and how a typed answer is compared.
- [Components and media](/course/components/): images, sound, shared components, the keyboard, and editor setup.
- [The parameter command](/course/cli/): every command and flag.
