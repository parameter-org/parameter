# {{title}}

A course for Parameter.

```
parameter check     check the course: its folder, its headers, and every lesson and question
parameter lock      after moving topics, record where they went, so learners keep their progress
```

Topics are folders in `src/` that hold `topic.mdx`. A question is a folder inside a topic
that holds `question.mdx`. Run `npm install` once: it installs TypeScript and
`@parameter-org/types`, the description of the `parameter` module a component imports, so an
editor knows the types and `parameter check` checks them.
`parameter.lock` is written by `parameter lock`: commit it, and do not edit it by hand.
