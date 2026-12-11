---
title: Builder
description: How a course's files become modules a page can load, with Parameter's reference builder.
---

A course is source: MDX files and the components they import. A player builds it when it opens it. An author does not run a build, and a course folder never holds built files: [Player API 5](/spec/player-api/#loading-a-course) has a player load a course from its source.

[Course format 7](/spec/course-format/) says what a course may contain and how a body renders. This page describes the reference builder, which `parameter check` uses and a player may embed.

```
topic.mdx, question.mdx ──▶ MDX compiler (JavaScript) ──┐
                                                        ├──▶ link (parameter-compiler) ──▶ one module per file
Balance.tsx, Listen.tsx ──▶ oxc (parameter-compiler) ───┘
```

## The shape of it

Every file of a course becomes one standard JavaScript module, and every module has an address the player chooses. A module that shows a lesson imports the lesson's components the way any module imports another, so a page loads a lesson with the same `import()` it would use for any module, and its own module loader follows the imports from there.

Nothing is bundled. A component that two lessons use is one module, loaded once, and both lessons get the same one. This is how a development server for a website works, such as Vite's.

## The two compilers

A course has two kinds of source, and each is compiled by the standard tool for it.

**MDX** is compiled by an MDX 3 compiler, in the dialect [Course format 7](/spec/course-format/#the-body) pins. Markdown becomes calls that make elements, a component written in the body becomes a call to that component, and every `import` line is kept as it is. The reference setup is `packages/course/mdx.ts`: the MDX project's own compiler, `@mdx-js/mdx`, with `remark-frontmatter` for the TOML header, `remark-gfm` for GitHub's Markdown, and the link rule as a small plugin of its own. A player can use any compiler that passes the rendering cases.

**Components**, `.tsx`, `.ts`, `.jsx`, and `.js`, are compiled by [oxc](https://oxc.rs), in `parameter-compiler`. Types are removed and JSX becomes calls. Nothing else changes: an import stays an import.

Neither compiler runs course code, and neither resolves an import.

## Linking

After a file is compiled, its imports still say what the author wrote: `./Balance.tsx`, `../../Balance.tsx`, `@course/components/Listen.tsx`, `react`. Linking turns each into an address the page can load: every `import`, every `export … from`, and every `import()` that names its file as a plain string. It happens in one place, `parameter-compiler`, for both kinds of file. It follows each import with `resolve_import` from `parameter-course`, which is the rule the course check uses, so a link cannot resolve one way when a course is checked and another way when it is shown.

| The author wrote | The module says |
| --- | --- |
| a link to a component or to another MDX file | the address of that file's module |
| a link to an image, a sound, or a video | the address of a small module whose default export is the file's address |
| a link to a stylesheet | the address of a module that puts the stylesheet's rules on the page when it is loaded |
| a link to a JSON file | the address of a module whose default export is the value |
| `parameter`, `react` | the address of the copy the player provides |
| anything else, or a link that leads nowhere | nothing: it is an error that names the import |

## The build, step by step

1. The player compiles every MDX file of the course: each lesson, prompt, and snippet.
2. `build_course` in `parameter-compiler` links each compiled file. For every component one of them imports, it compiles that component, links it, and follows its imports in turn.
3. It returns every module, by the path of the file it came from, and what failed.

The player says how a module is addressed, through the `Addresses` trait, and keeps or serves the modules as it likes. Step 2 reaches every file any lesson can ever load, so a component with a syntax error, or one that imports something that is not there, is found when the course is opened, and not when a learner reaches the lesson that uses it.

## Where each part runs

| Step | Where | Why there |
| --- | --- | --- |
| Finding topics and questions, reading headers, checking links and the graph | `parameter-course`, in Rust | It needs no JavaScript, and every tool needs the result. |
| Compiling MDX | JavaScript | The MDX compiler is JavaScript. |
| Compiling components | `parameter-compiler` | It is fast there, and it is next to linking. |
| Linking every import | `parameter-compiler`, with the rule from `parameter-course` | One rule for the check and the build. |
| Serving modules and media | the player | It holds the open course. |

There is an MDX compiler written in Rust, `mdxjs`. It would put the whole build in Rust. It is not used yet: its last release depends on a version of `swc` that does not compile against the `serde` the rest of the code needs, and it takes no plugins, which is how the JavaScript compiler does maths and code highlighting.

## The same build in `parameter check`

`parameter check` runs the build in Node. The `parameter` binary carries `packages/course/toolkit.ts`, bundled with the MDX compiler and React into one file. It compiles the MDX with the reference setup, `parameter-compiler` links the result and compiles the components, and the check renders each lesson and prompt once.

The bundled file is generated by `npm run build:cli-assets` and committed, so that `cargo install` needs no npm. CI fails when it differs from what the script writes.

## What this does not do

- **Packages.** There is no install step, so a course cannot import from npm. A course that needs a library carries the library's code as its own files.
- **Sandboxing.** A course's modules run with the player's privileges. Opening a course is trusting it.
- **A built form.** A course is its source, and every player builds it.

[Limits and what is next](/limits/) says what each of these would take.
