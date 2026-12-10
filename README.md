# Parameter

Desktop app for a course folder. It shows a lesson, asks a question, and spaces the reviews.

It is two systems. **Courses** describe and build the content: `crates/parameter-course` reads and checks a course folder, `crates/parameter-compiler` turns it into modules, `crates/parameter-cli` is the `parameter` command, and `packages/course` holds the MDX setup and the course check. **Studying** is a learner working through a course: `crates/parameter-study` replays the private attempt log with [FSRS](https://github.com/open-spaced-repetition/fsrs-rs) and chooses the next question, and the desktop app in `src-tauri` and `src` shows it. The study side takes a loaded course from the course side and never reads the folder itself. The course side knows nothing about learners.

## Run

```
npm install
npm run tauri dev
```

The app starts by asking for a course: one of the two that ship with it, or any folder. It remembers the last one. `examples/intervals` is four topics: higher pitch, octave, perfect fifth, then the C–G–C frame. Two questions play the notes with a component from the course.

## A course

A course is a folder. A topic is a folder that holds `topic.mdx`, and a question is a folder inside it that holds `question.mdx`. Each of those files starts with a short header of data: what the topic requires, and how a question is graded. The rest of the file is the lesson or the prompt, and it can use components the course brings with it.

```
course.toml
components/                         shared components
topics/
  01-foundations/                   a group
    02-equality/                    a topic: foundations/equality
      topic.mdx                     header, then the lesson
      Balance.tsx
      01-what-stays/
        question.mdx                a question
      02-keep-it-level/
        question.mdx
        Pick.tsx                    a file only this question uses
```

Everything else is the author's to arrange: folders nest freely, and any other file can sit beside the content. A number in front of a folder orders it and is not part of its name. A folder that starts with `_` is a draft, and is not in the course. Links are ordinary relative paths, and `@course/` is the course root.

```mdx
+++
[check]
kind = "exact"
accept = ["660", "660 Hz"]
+++

A note is 440 Hz. What frequency is a perfect fifth higher?
```

[Your first course](docs/src/content/docs/course/first-course.md) writes one from nothing. The layout is described once, in [Layout and names](docs/src/content/docs/course/layout.md). The app builds a course when it opens it, and [the builder](docs/src/content/docs/course/builder.md) says how. Check a course with both of these. The first reads the headers and the graph. The second builds and renders every lesson and question.

```
cargo install --path crates/parameter-cli    once: installs the `parameter` command
parameter check examples/intervals
npm run check:courses -- examples/intervals
```

Progress is one log per course, one line per rated attempt, kept in the app's own data folder and not in the course. It is described in [the attempt log](docs/src/content/docs/study/attempts.md).

## Checks

```
cargo test --workspace          both crates and the app's process
npm test                        the page's own logic
npm run check                   the page's types
npm run lint                    formatting and lint for the page, the scripts, and the example courses
npm run check:courses -- <dir>  type-check, build, and render every lesson and question of a course
npm run check:app               start the real app, choose a course, go through one lesson and one question, and exit
```

`cargo run --release -p parameter-study --example bench` times opening a course, building it, and answering, at several sizes. `npm run format` formats everything. `cargo test` also writes the TypeScript types in `src/bindings` from the Rust types the app's process sends the page. CI runs all of the above but `check:app`.

## Docs

`npm run docs` serves the docs site in `docs/`.

- [Writing a course](docs/src/content/docs/course/first-course.md): a walkthrough, then the layout, the headers, components, and the checks.
- [Using the app](docs/src/content/docs/study/using.md): keys, labels, retention, and where progress is kept.
- [Scheduling](docs/src/content/docs/study/scheduling.md): how the next question is chosen, and why.
- [Limits and what is next](docs/src/content/docs/limits.md): what is not built.

[AGENTS.md](AGENTS.md) maps the repository and says which page holds which rule, for anyone changing the code.

## Retention

The default target is 0.9. Set your own in `config.toml` in the app's config folder. On macOS that is `~/Library/Application Support/app.parameter.desktop/`, on Linux `~/.config/app.parameter.desktop/`, and on Windows `%APPDATA%\app.parameter.desktop\`.

```toml
retention = 0.9
```

The target must be from 0.5 through 0.99. It belongs to you, not to a course, and is not stored in the log.
