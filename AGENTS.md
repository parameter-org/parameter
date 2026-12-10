# Anneal

A desktop tutor over a course folder: Tauri v2, a React page, MDX courses, and a Rust library that schedules with FSRS. This file is the map for anyone, person or agent, about to change the repository.

## Where things are

| Path | What it is |
| --- | --- |
| `crates/anneal-core/src/parse.rs`, `validate.rs`, `files.rs` | Reading a course folder, its headers, its links, in one pass. |
| `crates/anneal-core/src/scheduler.rs` | The graph, the replay of the log, and the choice of the next question. |
| `crates/anneal-core/src/course.rs` | An open course: steps, grading, and appending to the log. |
| `crates/anneal-core/src/build.rs` | Compiling components with oxc and linking every import. |
| `crates/anneal-core/src/bin/anneal-validate.rs` | The command that checks a course. |
| `crates/anneal-core/tests/graph_stress.rs` | Simulated learners against the scheduler. |
| `crates/anneal-core/examples/bench.rs` | The benchmark. |
| `src-tauri/src` | The app's process: `commands.rs`, `protocol.rs` for the `course://` scheme, `settings.rs`. |
| `src` | The page: `App.tsx` for the chooser, `Session.tsx` for the cards, `mdx.ts` for the MDX compiler and the link rule, `course.ts` and `content.tsx` for building and showing a body, `anneal.ts` for what a course imports, `links.ts` for opening links, `app.css` for the look and the `--anneal-*` variables, `smoke.ts` for the self-check. |
| `src/bindings` | TypeScript types written by `cargo test` from the Rust types. Do not edit by hand. |
| `types/anneal.d.ts` | The one description of the `anneal` module a course imports. |
| `scripts/render-courses.tsx` | `npm run check:courses`. |
| `examples/intervals`, `examples/equations` | The courses that ship with the app. |
| `docs/src/content/docs` | The docs, as Markdown. Read them here, without building the site. |

## Which page holds which rule

Each rule is stated on one page. Read that page before changing the code behind it, and change the page in the same commit. Do not restate a rule on a second page: link to it.

| Rule | Page, under `docs/src/content/docs/` | Code |
| --- | --- | --- |
| Folder layout, names, numbering, `course.toml` | `course/layout.md` | `parse.rs`, `files.rs` |
| What a body can hold, header fields, the four checks, how a typed answer is compared | `course/topics-and-questions.md` | `parse.rs`, `course.rs`, `src/mdx.ts`, `src/links.ts` |
| Links, styling, the `anneal` module, media | `course/components.md` | `files.rs`, `build.rs`, `src/anneal.ts`, `src/app.css`, `types/anneal.d.ts` |
| Every error and warning | `course/checking.md` | `validate.rs` |
| Keys, labels, retention, where progress is kept | `app/using.md` | `src/Session.tsx`, `src-tauri/src/settings.rs`, `commands.rs` |
| Replay, learned, due, the next question, and the reason for each | `reference/scheduling.md` | `scheduler.rs` |
| The log's format and how a line is joined to the course | `reference/attempts.md` | `course.rs`, `scheduler.rs` |
| How a course is built and served | `reference/builder.md` | `build.rs`, `src-tauri/src/protocol.rs`, `src/course.ts` |
| Opening, grading, the commands, timings | `reference/app.md` | `course.rs`, `src-tauri/src/commands.rs` |
| Anything that is not built | `reference/limits.md` | |

`start/first-course.md` is a walkthrough. Its course was run through both checks when it was written. Run it through them again after a change to the format.

## Checks

Run all of these before saying a change is done.

```
cargo test --workspace                         the library and the app's process; also rewrites src/bindings
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
npm run lint                                   Biome, for the page, the scripts, and the example courses
npm run check                                  the page's types
npm test                                       the page's own logic
npm run check:courses -- examples/intervals examples/equations
npm run check:app                              starts the real window, studies one question, prints SMOKE PASS or SMOKE FAIL
npm --prefix docs run build                    the docs site
```

`npm run check:app` is the only check of the real window. A change to the page, the commands, or the course scheme is not verified without it.

`cargo run --release -p anneal-core --example bench` times opening, building, and answering.

## Decisions already made

- **No backward compatibility for old courses.** The format is `3`. Change it without a migration.
- **Course code is fully trusted.** There is no sandbox, on purpose.
- **Headers are TOML.**
- **Topics are linked by name, which is the path, and not by an id in the file.**
- **Edges live in the topic file.**
- **Content is found by file name, the way a site builder finds pages.** A folder with `topic.mdx` is a topic and a folder below it with `question.mdx` is a question, at any depth. The only layout rules are: no topic inside a topic, no question or topic inside a question, and a question is inside a topic. Do not add a required folder or a second form.
- **The newest stable Rust is fine.**
- **The scheduler is deterministic, and memory is FSRS's alone.** Do not add a formula for memory or a random source.
- **A course relies on the `--anneal-*` variables and on how plain elements look, and on no class name of the app.** Keep the variables. Do not use an app class in an example course.
- **The course folder is only source.** The app writes nothing into it.

## Writing the docs

Plain declarative sentences. Say what a thing does, then why. One rule, one page. A thing that is not built goes in `reference/limits.md` and nowhere else. A page starts by saying what it covers, so a reader who lands on it knows whether to stay.
