---
title: Checking a course
description: What parameter check does, and every error and warning it reports.
---

`parameter check` finds every problem in a course before a learner meets it. Run it in a course, or in a folder of courses for every course below it. [The parameter command](/course/cli/) says how to install it.

```
parameter check
parameter check --quick
```

| Step | What it checks | Needs |
| --- | --- | --- |
| The folder and the headers | The manifest, the layout, every header, every link, the graph, and `parameter.lock`. One pass in `parameter-course`, with no course code run. | nothing |
| Types | The components' types, when the course has a `tsconfig.json`. | TypeScript, installed in the course with `npm install` |
| The build | Every lesson and question compiled and every import linked, as the app does it. | Node |
| A render | Every lesson and question rendered once. | Node |

The first step has to pass for the build and the render to run, since a course that does not load cannot be built. `--quick` runs only the first two steps. A course with a `tsconfig.json` and no TypeScript is checked without its types, and a note says so.

The command exits 1 when any course has an error. Warnings are printed and do not fail the check. A missing `parameter.lock`, or one that does not account for every topic that has moved, is an error here: run `parameter lock`.

The app runs the first step and the build when it opens a course, and lists what either found before the first lesson. An error stays on screen and the course does not open. A warning stays on screen and the course opens.

The pass keeps going after a problem, so one bad file does not hide the next.

## What it reports

Every error and warning `parameter check` gives is one that [Course format 7](/spec/course-format/#8-errors-and-warnings) names: the specification is the list. Each is reported with the file it is in, from where you ran the command, and with the line and column when there is one:

```
error: TS2322: Type 'string' is not assignable to type 'number'. (line 3, column 9)
  --> src/components/Boom.tsx
error: question `getting-started/a-typed-answer` has no accepted answer
  --> src/01-getting-started/01-a-typed-answer/question.mdx
```

Some can only be found by `parameter check`, since the app does not look for them: a type error in a component, and a lesson or question that throws when it is rendered. In the app, a lesson that throws shows the error on its own card.

The build reaches every file any lesson can load, so a broken component is found when the course is opened and not when a learner reaches it. [Builder](/course/builder/) says how.
