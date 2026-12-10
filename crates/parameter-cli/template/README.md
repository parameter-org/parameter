# {{title}}

A course for Parameter.

```
parameter check     check the course: its folder, its headers, and every lesson and question
parameter lock      after moving topics, record where they went, so learners keep their progress
parameter build     build it into dist/, for a player to load
```

Topics are folders in `src/` that hold `topic.mdx`. A question is a folder inside a topic
that holds `question.mdx`. `parameter.d.ts` describes the `parameter` module a component
imports. Run `npm install` once so that `parameter check` checks the components' types too.
`parameter.lock` is written by `parameter lock`: commit it, and do not edit it by hand.
