---
title: Builder
description: How a course's files become modules a page can load, with Parameter's reference builder.
---

A course is its files as written: MDX files and the components they import. A player builds it when it opens it. An author does not run a build, and a course folder never holds built files: [the player specification](/spec/player/#loading-a-course) has a player load a course from its source.

[The course format](/spec/course/) says what a course may contain and how a body renders. This page describes the reference builder, which `parameter check` uses and a player may embed.

```
topic.mdx, question.mdx ──▶ Sätteri (parameter-compiler) ──┐
                                                           ├──▶ link (parameter-compiler) ──▶ one module per file
Balance.tsx, Listen.tsx ──▶ oxc (parameter-compiler) ──────┘
```

The whole build is Rust, in one crate, with one oxc.

## The shape of it

Every file of a course becomes one standard JavaScript module, and every module has an address the player chooses. A module that shows a lesson imports the lesson's components the way any module imports another, so a page loads a lesson with the same `import()` it would use for any module, and its own module loader follows the imports from there.

Nothing is bundled. A component that two lessons use is one module, loaded once, and both lessons get the same one. This is how a development server for a website works, such as Vite's.

## The two compilers

A course has two kinds of file, and each is compiled by the standard tool for it.

**MDX** is compiled by [Sätteri](https://github.com/bruits/satteri)'s MDX compiler, `satteri-mdxjs`, in the dialect [the course format](/spec/course/#the-body) pins: MDX 3, GitHub's Markdown with its alerts, definition lists, subscript and superscript, maths, and the TOML header as front matter, with nothing else turned on. Markdown becomes calls that make elements, a component written in the body becomes a call to that component, and every `import` line is kept as it is. Parameter adds the link rule: a Markdown link to a file is an error. Maths becomes MathML, converted with [math-core](https://github.com/tmke8/math-core). An alert becomes GitHub's markup for it, since Sätteri's tree does not keep its kind. A Markdown image of a course file becomes an import of the file, so it is linked like any other import and a player never resolves a path. `compile_mdx` in `parameter-compiler` is the whole setup. It also refuses a component used and neither imported nor defined, which could only throw when shown. A player can use any compiler that reads the dialect and passes the compile cases.

**Components**, `.tsx`, `.ts`, `.jsx`, and `.js`, are compiled by [oxc](https://oxc.rs), in `parameter-compiler`. Types are removed and JSX becomes calls. Nothing else changes: an import stays an import.

Neither compiler runs course code, and neither resolves an import.

## Linking

After a file is compiled, its imports still say what the author wrote: `./Balance.tsx`, `../../Balance.tsx`, `@/components/Listen.tsx`, `react`. Linking turns each into an address the page can load: every `import`, every `export … from`, and every `import()` that names its file as a plain string. It happens in one place, `parameter-compiler`, for both kinds of file. It follows each import with `resolve_import` from `parameter-course`, which is the rule the course check uses, so a link cannot resolve one way when a course is checked and another way when it is shown.

| The author wrote | The module says |
| --- | --- |
| a link to a component or to another MDX file | the address of that file's module |
| a link to an image, a sound, or a video | the address of a small module whose default export is the file's address |
| a link to a stylesheet | the address of a module that puts the stylesheet's rules on the page when it is loaded |
| a link to a JSON file | the address of a module whose default export is the value |
| `parameter`, `react` | the address of the copy the player provides |
| anything else, or a link that leads nowhere | nothing: it is an error that names the import |

## The build, step by step

1. `build_course` in `parameter-compiler` compiles every MDX file of the course: each lesson, prompt, and snippet.
2. It links each one. For every component one of them imports, it compiles that component, links it, and follows its imports in turn.
3. It returns every module, by the path of the file it came from, and what failed.

The player says how a module is addressed, through the `Addresses` trait, and keeps or serves the modules as it likes. Step 2 reaches every file any lesson can ever load, so a component with a syntax error, or one that imports something that is not there, is found when the course is opened, and not when a learner reaches the lesson that uses it.

## Where each part runs

| Step | Where | Why there |
| --- | --- | --- |
| Finding topics and questions, reading headers, checking links and the graph | `parameter-course`, in Rust | It needs no JavaScript, and every tool needs the result. |
| Compiling MDX | `parameter-compiler`, with Sätteri | It is Rust, and shares oxc with the rest of the build. |
| Compiling components | `parameter-compiler` | It is fast there, and it is next to linking. |
| Linking every import | `parameter-compiler`, with the rule from `parameter-course` | One rule for the check and the build. |
| Serving modules and media | the player | It holds the open course. |

Before Sätteri, MDX was compiled by the MDX project's own JavaScript compiler, `@mdx-js/mdx`. Sätteri gave the same HTML for every feature of the dialect when it replaced it.

## The same build in `parameter check`

`parameter check` builds the course with `build_course` and keeps none of the modules: a course that builds there builds in a player. Nothing in the build runs course code, so the command needs no JavaScript at all.

## What this does not do

- **Packages.** There is no install step, so a course cannot import from npm. A course that needs a library carries the library's code as its own files.
- **Sandboxing.** A course's modules run with the player's privileges. Opening a course is trusting it.
- **A built form.** A course is its files as written, and every player builds it.

[Limits and what is next](/limits/) says what each of these would take.
