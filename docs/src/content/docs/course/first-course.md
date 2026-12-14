---
title: Your first course
description: Write a two-topic course, check it, and open it in a player.
---

This page builds a small course about percentages. It has two topics, four questions, and one component. It takes about ten minutes. It needs the `parameter` command and Node: see [Installing it](/course/cli/#installing-it).

A finished course to read alongside is `examples/intervals` in this repository.

## 1. Create it

```
parameter init percent --title "Percentages" --source github.com/you/percent
cd percent
parameter check
```

`parameter init` writes a small course that already passes every check, so `parameter check` prints that it checked it. Look around it:

```
percent/
  parameter.toml      the manifest: the course's source and title
  parameter.lock      the history of its topics' names, for when you move them
  src/                the course: topics, questions, components
  tsconfig.json       for an editor
  package.json        TypeScript and the parameter module's types, for checking components
```

`parameter.toml`:

```toml
source = "github.com/you/percent"
title = "Percentages"
description = ""
parameter = "0.1"
```

`source` names the course, as a Go module's path does: the address it will be fetched from, without `https://`. A learner's answers are kept under it, so it stays the same when the course moves or improves. In a Git repository with a remote, `parameter init` writes the remote's address and needs no `--source`. `parameter` is the version of Parameter the course is written for; `parameter init` fills in its own. `parameter.lock` is written by `parameter lock` and you never edit it. It matters once you move topics around: see [Writing a good course](/course/writing/#numbers-drafts-and-moving-things).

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
    after/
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

A question is a folder inside the topic, holding `question.mdx`. Its body is the prompt, and says how the question is answered, with one of the two question elements it imports from `parameter`, the module every player gives a course.

`ten-percent/question.mdx` takes a typed answer, with `<Input>`. `answer` is what to type:

```mdx
import { Input } from "parameter"

What is 10% of 60? <Input answer="6" />
```

`a-quarter/question.mdx` shows its options to pick from, with `<Choice>`. The right one is marked `correct`:

```mdx
import { Choice, Option } from "parameter"

What is 25% of 100?

<Choice>
  <Option>20</Option>
  <Option correct>25</Option>
  <Option>40</Option>
</Choice>
```

Case and extra spaces do not matter in a typed answer, and anything else does. When there is more than one way to write it, list them: `answer={["0.25", "1/4"]}`.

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

`src/02-discount/after/question.mdx`:

```mdx
import { Input } from "parameter"

A shirt costs 50. It is 20% off. What do you pay? <Input answer="40" />
```

## 5. Check it

```
parameter check
```

It reads the headers and the graph, then builds every lesson, question, and component. A mistake is reported with the file it is in, and the line when it has one. [Checking a course](/course/checking/) lists what it can report.

It also fails, because the course has changed since `parameter.lock` was written: the two starter topics are gone and yours are new. Record that, and check again:

```
parameter lock
```

It asks what became of each starter topic. Answer that it was removed. Without a terminal to ask in, say so directly: `parameter lock --removed getting-started --removed components`. From now on, when you move or rename a topic, `parameter lock` records where it went, so anyone learning the course keeps their progress.

## 6. Open it

Open the folder in a player. In [Para](https://github.com/parameter-org/para), choose **Open a course folder…** and pick `percent`. It shows the first lesson, then its questions. A topic is learned after three right answers, and then `discount` is taught, because it requires `percent-of`.

## 7. A question with a component

A question can be anything a React component can draw. A question with no `<Choice>` and no `<Input>` is answered by a component of its own. A file that only one question uses goes in that question's folder.

```
src/02-discount/
  topic.mdx
  after/
    question.mdx
  pick-the-price/
    question.mdx
    Pick.tsx
```

`pick-the-price/question.mdx`:

```mdx
import Pick from "./Pick.tsx"

A coat costs 80. It is 25% off. What do you pay?

<Pick options={["55", "60", "65"]} correct="60" />
```

`pick-the-price/Pick.tsx` answers the question with `answer`: a score of 1 for the right price and 0 for any other, and the price picked, for the log. `answered` turns its buttons off once the question is answered.

```tsx
import { useQuestion } from "parameter";

export default function Pick({ options, correct }: { options: string[]; correct: string }) {
  const { answer, answered } = useQuestion();
  return (
    <p>
      {options.map((option) => (
        <button key={option} disabled={answered} onClick={() => answer({ score: option === correct ? 1 : 0, response: option })}>
          {option}
        </button>
      ))}
    </p>
  );
}
```

Run `parameter check` again. In the app, choose **Courses** and open the folder again to see the change.

## Next

- [Writing a good course](/course/writing/): how to cut topics, how many questions to write, and when to use each edge.
- [The course format](/spec/course/): every rule, header field, and error, and how a typed answer is compared.
- [Components and media](/course/components/): images, sound, shared components, the keyboard, and editor setup.
- [The parameter command](/course/cli/): every command and flag.
