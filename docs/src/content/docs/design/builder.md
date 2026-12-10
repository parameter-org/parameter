---
title: Builder
description: How the app turns the MDX of a course into what a learner sees.
---

A course is source: MDX files and the components they import. The app builds it. An author does not run a build, and a course folder never holds built files.

The builder is `src/build.ts`. The [course layout](/protocol/graph/) page says what a course may contain. This page says what happens to it.

## When

The app builds a course when it opens it, and keeps the result.

1. The app takes a fingerprint of the course: a hash over every file in the folder.
2. If it has kept a build under that fingerprint, it uses it. Nothing is built.
3. Otherwise it builds every lesson and every prompt, and keeps the result in its own cache, outside the course folder.

So a course is built once, and again only after a file in it changes. Showing a lesson during a session never waits on a build.

A lesson or a prompt that does not build stops the course from opening. The app lists the file and the reason, in the same list as a missing prerequisite or a bad header. A course that opens has built completely.

## What is built

The unit is one **body**: the MDX of one topic file or one question file, without its header. The library splits the header off and hands the app the body and the path of the file it came from. A course with ten topics and thirty questions is forty bodies, and forty small builds that do not depend on each other.

Each body is built in two steps.

**1. MDX to JavaScript.** The MDX compiler reads the body. Markdown becomes calls that make elements: a paragraph, a list, an image. A component written in the body, such as `<Balance left="x + 5" />`, becomes a call to that component. Every `import` line is kept as it is. The result is a JavaScript module whose default export is a React component. Nothing has been run.

**2. Bundling.** esbuild takes that module and follows its imports.

- A relative path, or one that starts with `@course/`, is a course file. The builder asks the app's process for it. The process finds the file, adding `.tsx`, `.ts`, `.jsx`, or `.js` when the link has no extension, and refuses a path that leaves the course or enters a hidden folder.
- A component file is compiled from TypeScript and JSX to JavaScript, and its own imports are followed the same way.
- Another `.mdx` file is a snippet. It goes through step 1 and is then treated as a component.
- An image or a sound that is imported becomes its contents, as a data address.
- `anneal`, `react`, and the JSX runtime are not bundled. Each becomes a lookup of the copy the app already has, so every lesson shares one React.
- Anything else is an error that names the import.

The output is one script for the body, with every course component it uses inside it.

Images written in Markdown, `![…](scale.svg)`, are not imports, so step 2 does not see them. The builder finds them in the body, reads each file, and keeps it beside the script, keyed by the address as written.

What is kept for a course is, for each body, its script and its images.

## Showing a body

When a lesson or a prompt comes up, the app runs its script once. That gives a React component. The app renders it inside the card, wrapped in two things:

- the attempt, so that a component calling `useAttempt()` gets a `submit` that reports to the question on screen, or one that does nothing when the body is a lesson
- an error boundary, so that a component that throws shows a message on its own card and the session goes on

The component is kept after its first run. Opening the same lesson again reuses it.

## Where each part runs

| Step | Where | Why there |
| --- | --- | --- |
| Finding topics and questions, reading headers, checking links and the graph | the library, in Rust | It needs no JavaScript, and the scheduler needs the result. |
| Splitting each header from its body | the library | One place decides what a header is. |
| Compiling MDX and bundling | the page, with esbuild compiled to WebAssembly | The compilers are JavaScript, and the app has no Node. |
| Reading course files for the build | the library | It keeps every read inside the open course. |
| Keeping the built course | the app's cache folder | A course folder stays source. |

The page never names a folder. The app's process remembers which course is open, and every command reads from that course only. Course code runs in the page, so this is what stops a course from reading files that are not its own.

## The same build outside the app

`npm run check:courses -- <course>` runs `src/build.ts` in Node, on every body the library reports, and then renders each result once. It is the same code with a different way to read files. An author, or a script that publishes a course, can run it to find a broken lesson before the app does.

## What this does not do

- **Packages.** There is no install step, so a course cannot import from npm. A course that needs a library carries the library's code as its own files.
- **Sandboxing.** A built script runs in the page with the app. Opening a course is trusting it. The app opens only the courses in this repository, and it has to ask before it opens one from anywhere else.
- **Large media.** An image or a sound is read whole and kept inside the build. That suits a diagram or a short clip. Long audio and video need to be served from the folder instead, and are not supported yet.
