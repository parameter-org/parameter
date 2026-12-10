# Parameter

A desktop tutor over a course folder: Tauri v2, a React page, MDX courses, and Rust that schedules with FSRS. This file is the map for anyone, person or agent, about to change the repository.

## Two systems

The repository is two systems, and a change belongs to one of them.

- **Courses** describe and build the content: the folder format, headers, checks, links, components, and the build into modules. They know nothing about a learner.
- **Studying** is a learner working through a course: the attempt log, FSRS replay, choosing the next question, and the app.

The study side depends on the course side, never the reverse. The one value between them is `parameter_course::Course`, a loaded course. `parameter-course` has no dependency on `parameter-study` or `fsrs`, and none on `parameter-compiler` either, so reading a course never compiles oxc. Keep it that way: if a course-side change seems to need the log or the scheduler, the change belongs on the study side.

## Where things are

**Courses**

| Path | What it is |
| --- | --- |
| `crates/parameter-course/src/parse.rs`, `files.rs` | Headers, `course.toml`, names, the kinds of file a course may hold, and the link rules, including `resolve_import`. |
| `crates/parameter-course/src/sources.rs` | Every MDX file a course has to compile. |
| `crates/parameter-course/src/validate.rs`, `graph.rs` | The one pass over a folder, and the check of the edges between topics. |
| `crates/parameter-course/src/course.rs` | `Course::load`: the loaded course handed to the study side. |
| `crates/parameter-course/src/check.rs`, `rating.rs` | What each check means, and the four ratings an answer ends in. |
| `crates/parameter-compiler` | Compiling components with oxc and linking every import. The only crate that depends on oxc. |
| `crates/parameter-cli` | The `parameter` binary: `parameter check <course>`. The package is `parameter-cli` and the binary is `parameter`. Install it with `cargo install --path crates/parameter-cli`, or run it without installing as `cargo run -p parameter-cli -- check <course>`. |
| `packages/course/mdx.ts` | The MDX setup: front matter, GitHub Markdown, and the link rule. The app imports it. |
| `packages/course/check.tsx` | `npm run check:courses`: type-check, build, and render every lesson and question. |
| `packages/course/parameter.d.ts` | The one description of the `parameter` module a course imports. |
| `examples/intervals`, `examples/equations` | Courses. The app ships them. |

**Studying**

| Path | What it is |
| --- | --- |
| `crates/parameter-study/src/scheduler.rs` | The graph, FSRS replay, learned and due, and the choice of the next question. |
| `crates/parameter-study/src/log.rs` | Reading and appending the attempt log. |
| `crates/parameter-study/src/session.rs` | `Session`: a loaded course and its log, asked for steps and given replies. |
| `crates/parameter-study/tests/graph_stress.rs` | Simulated learners against the scheduler. |
| `crates/parameter-study/examples/bench.rs` | The benchmark. |
| `src-tauri/src` | The app's process, package `parameter-app`: `commands.rs`, `protocol.rs` for the `course://` scheme, `settings.rs`. |
| `src` | The page: `App.tsx` for the chooser, `Session.tsx` for the cards, `course.ts` and `content.tsx` for building and showing a body, `runtime.ts` for the app's side of the `parameter` module, `links.ts` for opening links, `app.css` for the look and the `--parameter-*` variables, `smoke.ts` for the self-check. |
| `src/bindings` | TypeScript types written by `cargo test` from the Rust types of both crates. Do not edit by hand. |

`docs/src/content/docs` holds the docs as Markdown, in a `course/` section and a `study/` section. Read them there, without building the site.

## Which page holds which rule

Each rule is stated on one page. Read that page before changing the code behind it, and change the page in the same commit. Do not restate a rule on a second page: link to it.

| Rule | Page, under `docs/src/content/docs/` | Code |
| --- | --- | --- |
| Folder layout, names, numbering, `course.toml` | `course/layout.md` | `parse.rs`, `files.rs`, `validate.rs` |
| What a body can hold, header fields, the four checks, how a typed answer is compared | `course/topics-and-questions.md` | `parse.rs`, `check.rs`, `packages/course/mdx.ts`, `src/links.ts` |
| Links, styling, the `parameter` module, media | `course/components.md` | `files.rs`, `parameter-compiler`, `packages/course/parameter.d.ts`, `src/runtime.ts`, `src/app.css` |
| Every error and warning | `course/checking.md` | `validate.rs`, `graph.rs` |
| How a course is built and served | `course/builder.md` | `parameter-compiler`, `src-tauri/src/protocol.rs`, `src/course.ts` |
| Keys, labels, retention, where progress is kept | `study/using.md` | `src/Session.tsx`, `src-tauri/src/settings.rs`, `commands.rs` |
| Replay, learned, due, the next question, and the reason for each | `study/scheduling.md` | `scheduler.rs` |
| The log's format and how a line is joined to the course | `study/attempts.md` | `log.rs`, `session.rs` |
| Opening, grading, the commands, timings | `study/app.md` | `session.rs`, `src-tauri/src/commands.rs` |
| Anything that is not built | `limits.md` | |

`course/first-course.md` is a walkthrough. Its course was run through both checks when it was written. Run it through them again after a change to the format.

## Checks

Run all of these before saying a change is done.

```
cargo test --workspace                         both crates and the app's process; also rewrites src/bindings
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

`cargo run --release -p parameter-study --example bench` times opening, building, and answering.

## Decisions already made

- **Two systems, one direction.** The study side depends on the course side through `Course`, and never the reverse. `parameter-course` does not depend on `fsrs`.
- **The course side is three crates.** `parameter-course` is the model and stays light. `parameter-compiler` holds everything that needs oxc. `parameter-cli` is the binary, so command-line dependencies never reach a library. TypeScript generation is the `ts` feature, which only the app turns on.
- **The workspace sets the version, edition, licence, shared dependencies, and lints** in the root `Cargo.toml`. A crate takes them with `.workspace = true`. A crate's folder has the crate's name.
- **No backward compatibility for old courses.** The format is `3`. Change it without a migration.
- **Course code is fully trusted.** There is no sandbox, on purpose.
- **Headers are TOML.**
- **Topics are linked by name, which is the path, and not by an id in the file.**
- **Edges live in the topic file.**
- **Content is found by file name, the way a site builder finds pages.** A folder with `topic.mdx` is a topic and a folder below it with `question.mdx` is a question, at any depth. The only layout rules are: no topic inside a topic, no question or topic inside a question, and a question is inside a topic. Do not add a required folder or a second form.
- **The newest stable Rust is fine.**
- **The scheduler is deterministic, and memory is FSRS's alone.** Do not add a formula for memory or a random source.
- **A course relies on the `--parameter-*` variables and on how plain elements look, and on no class name of the app.** Keep the variables. Do not use an app class in an example course.
- **The course folder is only source.** The app writes nothing into it.

## Writing the docs

Plain declarative sentences. Say what a thing does, then why. One rule, one page. A thing that is not built goes in `limits.md` and nowhere else. A page starts by saying what it covers, so a reader who lands on it knows whether to stay.
