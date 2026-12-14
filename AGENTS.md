# Parameter

The Parameter standard, and the tools for it: the course format, the log, and the player specification, with the `parameter` command, the Rust crates that implement them, and a conformance suite. This file is the map for anyone, person or agent, about to change the repository.

## The standard and its players

This repository is the standard and its reference tools. A player, the program that shows a course to a learner, is built on it in a repository of its own. [Para](https://github.com/parameter-org/para), a desktop app, is one. It depends on the crates here, pinned to a version, and nothing here depends on it.

- **What belongs here** is what has to be the same in every player: the course format, the log and how it joins a course, the player specification, and the tools for authors. `parameter-course` reads and checks a course, `parameter-compiler` builds it, `parameter-log` finds, writes, merges, and joins the log, and `parameter-cli` is the command.
- **What does not** is a player's own choice: a scheduler, a window, keys, layout, or settings. If a change seems to need one, it belongs in a player.

`parameter-course` has no dependency on `parameter-compiler`, so reading a course never compiles oxc. Keep it that way. None of the crates knows about a page or TypeScript: a player keeps its own copies of the values it sends its page.

## Where things are

**Courses**

| Path | What it is |
| --- | --- |
| `crates/parameter-course/src/manifest.rs` | `parameter.toml`: its top-level keys, `Version` and `VERSION`, the version of Parameter a course asks for and the one this is, `find_course`, which walks up to a manifest, and `find_courses`, which finds every course below a folder. |
| `crates/parameter-course/src/git.rs` | What a checkout says about a course, read with gitoxide (`gix`) as Git reads it, `insteadOf` and includes too: `remote_source`, the source its remote and folder give, which `parameter init` writes and `parameter check` compares with the manifest's, and `revision`, the commit a checkout is at, which a player records in the log. |
| `crates/parameter-course/src/history.rs` | `parameter.lock`: what became of moved topics, following a name, and guessing a move from where a topic's questions went. |
| `crates/parameter-course/src/parse.rs`, `files.rs` | Headers, names, typed-answer matching (NFC, spacing, case), the kinds of file a course may hold, and the link rules, including `resolve_import`. `@/` is the source folder. |
| `crates/parameter-course/src/sources.rs` | Every MDX file a course has to compile. |
| `crates/parameter-course/src/validate.rs`, `graph.rs` | The one pass over a folder, and the check of the edges between topics. |
| `crates/parameter-course/src/course.rs` | `Course::load`: the loaded course a player takes. |
| `crates/parameter-log` | The log: finding its folder (`Home`), writing a session's file of answers and lessons (`Writer`), reading and merging every file (`Log`), and joining a course's lines to the course as it is now, through `parameter.lock` (`join`, `join_lessons`). Also `hash`, which names a file as it was shown. |
| `crates/parameter-course/src/mdx.rs` | One MDX file parsed once, with Sätteri, and its `import`/`export` statements with oxc: what it links to, its components and which it neither imports nor defines, its links, and the question elements it imports. Also `DIALECT`, the Markdown options every body is parsed with. It also gives the header (`+++` TOML, as Sätteri's front matter node) and the parser's syntax errors. The builder compiles this same tree (`compile_hast_arena`), so a body is parsed once; `tests/same_output.rs` fails if that ever differs from `satteri_mdxjs::compile`. Nothing reads lines of text: derive what a tool needs from this tree. |
| `crates/parameter-course/src/body.rs` | How a question is answered, read from its parsed file: `<Choice>` and its `<Option>`s, `<Input>`, or neither (a component of the course's own). |
| `crates/parameter-course/src/check.rs` | How each question is graded: the result of an answer, a score and whether it passed the question's `pass` mark. |
| `crates/parameter-compiler` | The builder: compiling lessons and prompts with Sätteri's MDX compiler (`mdx.rs`, with Parameter's link rule), compiling components with oxc, and linking every import. The only crate that depends on oxc or Sätteri. There is no built form of a course: a player loads the source. |
| `crates/parameter-cli` | The `parameter` binary: `init`, `check`, `lock`, `list`, one file each, with `select.rs` for which courses a command works on, and `types.rs` for `tsc`. `lock.rs` records moved topics and fixes the `requires` that named them. The package is `parameter-cli` and the binary is `parameter`. Install it with `cargo install --path crates/parameter-cli`, or run it as `cargo run -p parameter-cli -- <command>`. |
| `crates/parameter-cli/template` | The course `parameter init` writes. It must pass `parameter check`; the CLI's tests check that. |
| `packages/types` | `@parameter-org/types`: `index.d.ts`, the one description of the `parameter` module a course imports. Versioned with everything else. A root npm workspace, so the examples resolve it as a course does. |
| `examples` | Two courses, `intervals` and `equations`: the reference courses. Para ships them. |
| `brand` | The logo, generated from a curve by `brand/butterfly.mjs`, and `tokens.css`, the palette and fonts the docs build on. |


The logo and favicons are written by `node brand/butterfly.mjs` from the butterfly curve, into `brand/`, `docs/src/assets/`, and `docs/public/`. Change the script, not the files. The docs site's look is `docs/src/styles/parameter.css`, built on `brand/tokens.css`, with the code block colours in `docs/astro.config.mjs`. After changing those, delete `docs/node_modules/.astro` before building, or pages keep linking the old code stylesheet.

`docs/src/content/docs` holds the docs as Markdown, in a `course/` section and a `spec/` section. Read them there, without building the site.

## Which page holds which rule

Each rule is stated on one page. Read that page before changing the code behind it, and change the page in the same commit. Do not restate a rule on a second page: link to it.

The rules that other programs depend on are in three specifications, under `docs/src/content/docs/spec/`. They are the standard: change them slowly, version them, and add conformance cases (below) with every change. The guides in `course/` teach by example and link to the specifications for the rules.

| Rule | Page, under `docs/src/content/docs/` | Code |
| --- | --- | --- |
| The folder, `parameter.toml`, its source, names, order, headers, `requires`, results and grading, links, `parameter.lock`, every error and warning | `spec/course.md` | `manifest.rs`, `git.rs`, `parse.rs`, `files.rs`, `validate.rs`, `graph.rs`, `history.rs`, `check.rs`, `parameter-compiler/src/mdx.rs` |
| The `parameter` module, what a player provides, loading a course from its files, showing and styling a body | `spec/player.md` | `packages/types/index.d.ts` |
| The log: where it is, its files, its lines (an answer, a lesson), reading and merging, joining a line to the course | `spec/log.md` | `parameter-log` |
| Every command and flag of `parameter`, its output, and its exit status | `course/cli.md` | `parameter-cli` |
| How a course is built | `course/builder.md` | `parameter-compiler` |
| Anything that is not built | `limits.md` | |

`course/first-course.md` is a walkthrough. Its course was run through `parameter check` when it was written. Run it again after a change to the format.

## Checks

Run all of these before saying a change is done.

```
cargo test --workspace                         every crate, and the conformance suite
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
npm run lint                                   Biome, for packages/types, brand, and the example courses
npm run check                                  the types of packages/types
cargo run -q -p parameter-cli -- check examples   every example course, built, its lock file current
npm --prefix docs run build                    the docs site
```

The conformance suite in `conformance/` runs inside `cargo test --workspace`, with no Node. `conformance/README.md` says how a case is laid out.

A change that a player has to follow, such as a new field or a new rule, is checked in a player too: Para pins a release, builds with `parameter-compiler`, and runs its own checks, including its self-check in the real window, against the crates.

## Decisions already made

- **The standard and its players are separate repositories, one direction.** Decided on 2026-12-11: players such as Para depend on the crates here, pinned to a version, and nothing here depends on a player. `parameter-course` does not depend on `fsrs`.
- **Four crates.** `parameter-course` is the model and stays light. `parameter-compiler` holds everything that needs oxc. `parameter-log` is the log. `parameter-cli` is the binary, so command-line dependencies never reach a library. None of them generates TypeScript or knows of a page: a player owns its own types.
- **The workspace sets the version, edition, licence, shared dependencies, and lints** in the root `Cargo.toml`. A crate takes them with `.workspace = true`. A crate's folder has the crate's name.
- **The formats are the product, and the programs are one implementation of them.** The course format, the player specification, and the log are specified and versioned. The scheduler is not part of the standard. A question reports a **result**, a score from 0 to 1 and whether it reached the question's `pass` mark, and never a memory model's grade: a player's scheduler, such as Para's, turns a result into a grade itself. `requires` is a fact about content: a player does not teach a topic before what it requires, and anything else it does with the graph is its own.
- **No backward compatibility while in development.** Change the format without a migration, and say in the changelog how to move a course.
- **Course code is fully trusted.** There is no sandbox, on purpose.
- **Headers are TOML.**
- **Topics are linked by name, which is the path, and not by an id in the file.**
- **Edges live in the topic file.**
- **A course is `parameter.toml` and `src/`, like a crate, and the spec is kept small.** The manifest is four top-level keys, with no table: `source`, `title`, `parameter` (the version of Parameter it is written for), and `description`. On 2026-12-14 the user decided a course declares its `source`, as `go.mod` declares a module's path: the address it is fetched from, without a scheme. The user chose `source` over `module` (which clashes with JavaScript modules and "the `parameter` module"), `name` (confusing beside `title`), and `repo`/`remote` (wrong for a course in a subfolder, and for a fork). So "source" means only that: in prose a course's MDX and components are "its files", never "its source". The `[course]` table was dropped the same day: the file describes one thing. Working it out from the Git remote broke identity for a copy outside Git, an archive, or a clone without a remote. A fork that improves a course keeps the source; a different course names its own. A rewrite keeps its source and records removed topics in `parameter.lock`; there is no `/v2` convention. (On 2026-12-10 `name` was removed; `source` replaces it, and `name` stays an unknown key.) `src/` is fixed. `requires` is the only edge. On 2026-12-09 the user dropped `practice` edges (they made courses harder to write), `aliases`, workspaces, and the `src` setting: do not add them back without being asked. They are on `limits.md` with what would bring them back. On 2026-12-09 the user also flattened the question header (no `[check]` table), made folder order a natural sort, cut answer matching to trim, spacing, and case, made a result a score and a response (effort is the player's, in the log), required file extensions in imports, and trimmed the manifest to the title, the version of Parameter, and the description.
- **Content is found by file name, the way a site builder finds pages.** A folder with `topic.mdx` is a topic and a folder below it with `question.mdx` is a question, at any depth. The only layout rules are: no topic inside a topic, no question or topic inside a question, and a question is inside a topic. Do not add a required folder or a second form.
- **Moved topics are recorded in `parameter.lock`, written by `parameter lock`, never by hand.** One kind of record, a name and what it became, covers renames, splits, merges, and removals. The file also keeps the topics as of its last run, so the next run can tell what changed. `parameter lock` records the certain cases, asks about the rest, and fixes the `requires` that named moved topics. `parameter check` fails when it is missing or does not account for every moved topic, though the course format calls that only a warning, so players still open the course. `check` never writes it: the tools stay separate, as `uv lock` and `cargo build --locked` are.
- **Courses are versioned with Git, as Go modules are.** Decided on 2026-12-10: a course is a Git repository or a folder in one, a version is a Git tag, and publishing is pushing the tag. Do not add a `version` field to `parameter.toml` or a registry to publish to. A learner's progress follows renames that Git's history records. `limits.md` says what is still to build.
- **A course is its files as written, and there is no built form of it.** Decided on 2026-12-10: a player loads a course from its files and compiles it itself, as Go builds modules from source. `course.json`, the built folder, and `parameter build` were removed, and the player specification says so. Do not add a built format to the standard: a form for a system that cannot read the source is an export, the tool's own. The build is Rust, as one library a player embeds: MDX with Sätteri's compiler, components with oxc. Sätteri and the builder share one oxc version, set in the root `Cargo.toml`: move them together. Decided on 2026-12-11.
- **`parameter` is all Rust, and runs no course code.** Decided on 2026-12-11: `check` validates, builds, and type-checks (with the course's own `tsc`, when installed) and never renders, so checking a course you did not write is safe and the command needs no Node. A component that throws when shown is found in a player. Do not add a render step, or any other JavaScript, to the command. The dialect is MDX 3 and GitHub's Markdown, by their own specifications; `conformance/compile` holds Parameter's own rules, run by `parameter-compiler`.
- **One version for everything.** Decided on 2026-12-11. The specifications, the command, the crates, and `@parameter-org/types` share one semver version, set once as `version` in the root `Cargo.toml`; `packages/types/package.json` must match it, and a test checks that. A course writes `parameter = "<major>.<minor>"` in its manifest: the oldest version that reads it. A patch changes tools only, a minor adds, a major breaks (before 1.0 a minor may break). Every specification change goes in `docs/src/content/docs/spec/changelog.md` with how to move a course. Do not give a specification a number of its own again.
- **Releasing is one tag.** Raise the version in `Cargo.toml` and `packages/types/package.json`, add the changelog entry, then tag `v<version>` and push the tag: `.github/workflows/release.yml` checks the tag against both, packs the types, and makes the release.
- **A Markdown image of a course file is an import of it.** The builder (`images_to_imports` in `mdx.rs`) rewrites it, so a player resolves no path. Do not give players a path to resolve.
- **Conformance has three kinds of case beyond courses, grading, and logs.** `compile/` (a body compiles or not), `build/` (a course with components builds, or fails in a named file), and `player/`, a course a player opens, whose cards check the player specification and say pass or fail. All but `player/` run in `cargo test`; CI checks `player/` stays a valid course.
- **Licence: MIT OR Apache-2.0**, for code and specifications. Courses are their authors' to license.
- **While in development, everything stays at 0.1.0.** Changes go into the 0.1.0 changelog entry and the `v0.1.0` release is cut again (delete the release and tag, tag the new commit). Decided on 2026-12-11; nobody depends on it yet. Move to 0.2.0 once someone does.
- **A question is answered in its body, with the question elements it imports from `parameter`.** Decided on 2026-12-12, replacing the header's `kind`. `Choice`, `Option`, and `Input` are exports of the `parameter` module, imported explicitly as Astro and Docusaurus import their built-in components (the user chose this over MDX's provided `components` on 2026-12-13, as more idiomatic), and described in `@parameter-org/types`, which is only a description: the player implements the module. Only a question's own file imports them; a lesson, a snippet, or a component that does is an error, since its answer could not be read. An option holds anything a body holds. Their attributes are literals, so `parameter-course` reads the answer from the syntax tree with nothing run, and grading stays the same in every player. With neither, a component of the course's own answers. The header holds only `pass`. The user cut the set to these two on purpose: `Recall` (self-graded, Again/Hard/Good/Easy), `Order`, `Match`, multiple-select, and numeric input were researched and left for later, and grading free text with an LLM was discussed for a future `Recall`. Add one only when asked.
- **Use the established library, not hand-written parsing.** Decided on 2026-12-13. MDX is Sätteri's (parse once, compile the same tree); CSS is Lightning CSS (as in Astro's compiler), which finds `@import` and `url()` and reports syntax errors; JavaScript is oxc; TOML is written with `toml_edit`; a string written into JavaScript goes through `js_string` (JSON), never Rust's `{:?}`. Sätteri's Rust plugin API (0.6.3) cannot yet add new text to the tree (`NewNode::Raw` is unimplemented), so images become imports in an oxc pass over the compiled module, as an MDX recma plugin would; move it to a Sätteri plugin once that lands. Maths is TeX converted to MathML Core with `math-core` when a body is compiled (decided on 2026-12-14: the builder does it so every player shows the same MathML with no script; Sätteri parses `$…$`, and an oxc pass replaces its `language-math` code with the MathML, as images become imports); inline maths with a space just inside its dollars is an error, so prices never turn into maths. The same day the user turned on GitHub's alerts, definition lists, and sub/superscript from Sätteri's parser, and left off directives, wikilinks, and smart punctuation. Sätteri's tree drops an alert's kind, so the compiler reads it from the quote's first line and an oxc pass writes GitHub's alert markup. A Git checkout is read with `gix`; typed answers are case-folded with `caseless`; the command's colour goes through `anstream`/`anstyle`; `parameter lock` replaces files with `atomic-write-file`, so a stop partway never leaves half a file. Import resolution, `clean`, folder order (`natural_order`), the `"0.1"` version, and the cycle check stay ours on purpose: each is a rule of the specification that a general library states differently.
- **One log per person, a folder of JSONL files, shared by every player.** Decided on 2026-12-11. Each writer (one player session on one device) appends to a file named by a UUIDv7 made when the file is started, `<uuid>.jsonl` (decided 2026-12-14: a UUIDv7 is unique, so the name needs no date and there is no device id; files are not rotated by month), so nothing is locked (Maildir's lesson) and sync tools only copy files; readers merge every file, keep each `id` once, and skip bad lines instead of refusing the log (journalctl's lesson). Every line has a `kind`: `answer` or `lesson` (added 2026-12-12; `reveal` and `skip` were considered and left for later), and nothing else: retractions were dropped on 2026-12-14, since no player wrote one; readers pass over kinds they do not know, so more can be added in a minor version. It names content by course, version, and `hash`, and never copies it. A player may keep a database as a cache, never as the truth. Do not add file locking or a required server.
- **Three specifications, named for the three things: Course, Player, Log.** Decided on 2026-12-12. In prose they are "the course format", "the player specification", and "the log"; the code-level API is "the `parameter` module", never "the API" (the crates and the command have APIs too). A component calls `useQuestion()`, which gives `answer(result)` and `answered`; the word "attempt" is gone. A program that shows a course is a "player", the person is a "learner".
- **The newest stable Rust is fine.**
- **A course relies on the `--parameter-*` variables and on how plain elements look, and on no class name of any player.** Keep the variables. Do not use a player's class in an example course.
- **The course folder is only the author's files.** No tool and no player writes into it, except `parameter init` and `parameter lock`, which an author runs.

## Writing the docs

Plain declarative sentences. Say what a thing does, then why. One rule, one page. A thing that is not built goes in `limits.md` and nowhere else. A page starts by saying what it covers, so a reader who lands on it knows whether to stay.
