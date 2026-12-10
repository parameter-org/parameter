---
title: Builder
description: How the app turns the files of a course into what a learner sees.
---

A course is source: MDX files and the components they import. The app builds it. An author does not run a build, and a course folder never holds built files.

[Layout and names](/course/layout/) and [Components and media](/course/components/) say what a course may contain. This page says what happens to it.

```
topic.mdx, question.mdx ──▶ MDX compiler (in the page) ──┐
                                                         ├──▶ link (Rust) ──▶ modules in memory ──▶ course://localhost/<path>
Balance.tsx, Listen.tsx ──▶ oxc (in Rust) ────────┘
```

## The shape of it

Every file of a course becomes one standard JavaScript module, and every module has an address. A module that shows a lesson imports the lesson's components the way any module imports another. The page loads a lesson with the same `import()` it would use for any module, and its own module loader follows the imports from there.

Nothing is bundled. A component that two lessons use is one module, loaded once, and both lessons get the same one.

This is how a development server for a website works, such as Vite's. The difference is that the server here is the app's own process, and it serves the open course and nothing else.

## When

The app builds a course once, when it opens it. A lesson or a prompt that does not build stops the course from opening. The app lists the file and the reason, in the same list as a missing prerequisite or a bad header. A course that opens has built completely, and showing a lesson during a session never waits on a compiler.

## The two compilers

A course has two kinds of source, and each is compiled by the standard tool for it.

**MDX** is compiled by the MDX project's own compiler, `@mdx-js/mdx`. Markdown becomes calls that make elements: a paragraph, a list, an image. A component written in the body, such as `<Balance left="x + 5" />`, becomes a call to that component. Every `import` line is kept as it is. The compiler is JavaScript, so it runs in the page. Its options are in one place, `packages/course/mdx.ts`: GitHub's Markdown, and a rule that a link leads to the web. It is given the whole file. The TOML header is frontmatter, which the compiler steps over with the standard `remark-frontmatter` plugin, so a line number in an error is a line of the file.

**Components**, `.tsx`, `.ts`, `.jsx`, and `.js`, are compiled by [oxc](https://oxc.rs), in the app's process. Types are removed and JSX becomes calls. Nothing else changes: an import stays an import.

Neither compiler runs course code, and neither resolves an import.

## Linking

After a file is compiled, its imports still say what the author wrote: `./Balance`, `../../Balance`, `@course/components/Listen`, `react`. Linking turns each into an address the page can load: every `import`, every `export … from`, and every `import()` that names its file as a plain string. It happens in one place, `parameter-compiler`, for both kinds of file. It follows each import with `resolve_import` from `parameter-course`, which is the rule the course check uses, so a link cannot resolve one way when a course is checked and another way when it is shown.

| The author wrote | The module says |
| --- | --- |
| a link to a component or to another MDX file | the address of that file's module |
| a link to an image, a sound, or a video | the address of a small module whose default export is the file's address |
| a link to a stylesheet | the address of a module that puts the stylesheet's rules on the page when it is loaded |
| a link to a JSON file | the address of a module whose default export is the value |
| `parameter`, `react` | the address of a module that hands on the copy the page already has |
| anything else, or a link that leads nowhere | nothing: it is an error that names the import |

## The build, step by step

1. The page asks for every MDX file of the course: each lesson, prompt, and snippet.
2. The page compiles each one and sends the results back together.
3. `build_course` in `parameter-compiler` links each compiled file. For every component one of them imports, it compiles that component, links it, and follows its imports in turn.
4. The process keeps every module in memory, by the path of the file it came from, and returns what failed.

Step 3 is one function. The app, `parameter check`, and `parameter build` all call it, and differ only in how a module is addressed.

Step 3 reaches every file any lesson can ever load. A component with a syntax error, or one that imports something that is not there, is found when the course is opened, and not when a learner reaches the lesson that uses it.

## Serving

The process answers one scheme, `course://localhost/<path>`, where the path is a file of the open course.

| Asked for | Answered with |
| --- | --- |
| an `.mdx` file, a component, a stylesheet, or a JSON file | the module built for it |
| an image, a sound, or a video | the file. A request for a range of bytes reads only that range from disk, at most a megabyte at a time, which is how a player seeks and why a long video is never held in memory whole. |
| a media file with `?module` | a module that exports the file's address |
| `@app/react`, `@app/parameter`, `@app/react/jsx-runtime` | a module that exports what the page has under that name |

A path that leaves the course, or enters a hidden folder, is refused. The scheme serves the open course only, so course code can load its own files and nothing else on the machine.

A course's modules import `react` by name and get the page's copy. A course does not carry its own React, and a component from a course can use state and effects alongside the app.

## Showing a body

When a lesson or a prompt comes up, the page imports its module, which gives a React component, and renders it inside the card, wrapped in two things:

- the attempt, so that a component calling `useAttempt()` gets a `submit` that reports to the question on screen, or one that does nothing when the body is a lesson
- an error boundary, so that a component that throws shows a message on its own card and the session goes on

A Markdown image, `![…](scale.svg)`, is not an import. The page turns its address into the file's address on the course scheme, from the file the image is written in. A sound or a video is imported, and the author writes the `<audio>` or `<video>` tag.

## Where each part runs

| Step | Where | Why there |
| --- | --- | --- |
| Finding topics and questions, reading headers, checking links and the graph | `parameter-course`, in Rust | It needs no JavaScript, and a study tool needs the result. |
| Compiling MDX | the page | The MDX compiler is JavaScript. |
| Compiling components | `parameter-compiler` | It is fast there, and it is next to linking. |
| Linking every import | `parameter-compiler`, with the rule from `parameter-course` | One rule for the check and the build. |
| Serving modules and media | the app's process | It holds the open course, and nothing else can be asked for. |

There is an MDX compiler written in Rust, `mdxjs`. It would put the whole build in `parameter-course`. It is not used: its last release depends on a version of `swc` that does not compile against the `serde` the rest of the app needs, and it takes no plugins, which is how the JavaScript compiler does maths and code highlighting.

## The same build outside the app

`parameter check` and `parameter build` run the build without the app. The `parameter` binary carries `packages/course/toolkit.ts`, bundled with the MDX compiler and React into one file, and runs it with Node. It compiles the MDX with the same options the page uses, from `packages/course/mdx.ts`. `parameter-compiler` links the result and compiles the components, the same as in the app. The check then renders each lesson and prompt once in Node.

The bundled file is generated by `npm run build:cli-assets` and committed, so that `cargo install` needs no npm. CI fails when it differs from what the script writes.

## A built course

`parameter build` writes a course to a folder, `dist/` by default. It is the form of a course that any player can load, from a web server or from disk.

```
dist/
  course.json                                 what the course is
  src/01-foundations/02-equality/
    topic.mdx.js                              the lesson, as a module
    Balance.tsx.js                            a component it imports
    scale.svg                                 every image, sound, and video in src/
    04-keep-it-level/question.mdx.js          a prompt
  src/snippets/both-sides.mdx.js
```

Every course file a body can load becomes a standard JavaScript module at its own path with `.js` added. A module imports another by a relative path, so the folder can be served from anywhere. A media file a script imports gets a module too, whose default export is the file's address. A Markdown image names its file by a path relative to the body, and the file is beside it.

The modules import what a player provides by the bare names `react`, `react/jsx-runtime`, and `parameter`. A page maps those to its own copies with an import map:

```html
<script type="importmap">
  { "imports": { "react": "/vendor/react.js", "react/jsx-runtime": "/vendor/jsx-runtime.js", "parameter": "/player/parameter.js" } }
</script>
```

The `parameter` module a player provides has to match [the one a course is written against](/course/components/#the-parameter-module).

`course.json` describes the course:

```json
{
  "format": 4,
  "name": "parameter/equations",
  "title": "Linear equations",
  "description": "Solving for x, from adding integers to an unknown on both sides.",
  "authors": ["The Parameter contributors"],
  "license": "MIT",
  "repository": null,
  "topics": [
    {
      "name": "solving/one-step",
      "title": "One-step equations",
      "requires": ["foundations/equality", "foundations/integers"],
      "practice": ["foundations/equality"],
      "aliases": [],
      "order": [2, 1],
      "lesson": "src/02-solving/01-one-step/topic.mdx.js",
      "questions": [
        {
          "name": "solving/one-step/undo-adding",
          "prompt": "src/02-solving/01-one-step/01-undo-adding/question.mdx.js",
          "check": { "kind": "exact", "accept": ["x = 5"] }
        }
      ]
    }
  ]
}
```

| Field | Value |
| --- | --- |
| `format` and the course's own fields | From `parameter.toml`, with what it takes from its workspace filled in. |
| `topics[].name`, `requires`, `practice`, `aliases` | As on [Topics and questions](/course/topics-and-questions/). |
| `topics[].order` | The numbers on the topic's path, outermost first. Empty when the author numbered nothing. |
| `topics[].lesson` | The module of the lesson, or `null` for a topic with no lesson. |
| `topics[].questions` | In the order they are asked. |
| `check` | `kind` is `exact` with `accept`, `choice` with `choices` and `answer`, `self` with `criterion`, or `custom`. |

The answer keys are in `course.json`, because a player has to grade with them. A built course is the author's whole course, not something to hide answers in.

`course.json` is written from structs of its own in `parameter-compiler`, not from the library's types, so it changes only when the format does.

## What this does not do

- **Packages.** There is no install step, so a course cannot import from npm. A course that needs a library carries the library's code as its own files.
- **Sandboxing.** A course's modules run in the page with the app. Opening a course is trusting it.
- **Keeping a build between runs in the app.** The app builds the course again each time it opens it, in memory. `parameter build` is the way to keep a build.

[Limits and what is next](/limits/) says what each of these would take.
