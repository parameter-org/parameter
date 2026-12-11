---
title: Limits and what is next
description: What Parameter does not do, in one list, with what each would take.
---

Everything on this page is not built. Other pages link here instead of saying "not yet" themselves.

## Courses

| Not built | What there is now | What it would take |
| --- | --- | --- |
| **Asking before a course is opened** | A course's components run with the app's privileges, with no sandbox. The app opens any folder the person chooses without a question. | A prompt the first time a folder is opened, and a content security policy for the page. |
| **Opening a course from a link** | A course is a folder on disk. Someone who wants a course from a repository clones it. | `parameter add <url>` and "Open from URL" in the app, cloning the repository with its history into the app's own data folder, and the prompt above. |
| **Packages** | A course imports its own files, `parameter`, and `react`. A course that needs a library carries the code. | An install step, which the format avoids on purpose. |
| **A stylesheet that names a file, and scoped class names** | A stylesheet's rules apply to the whole page, so a course prefixes its class names. A `url()` to a course file and an `@import` are errors. | Rewriting the addresses in a stylesheet, and CSS modules. |
| **Maths and code highlighting** | A lesson shows them as plain text, or with a component the course brings. | Plugins for the MDX compiler, which takes them. |
| **Settings for a group** | A group is a folder and nothing more. It has no title of its own. | A file such as `group.toml`. |
| **Composing two courses** | Topic names are local to one course. Nothing lets one course require a topic of another. | Dependencies, below, and topic names that include the course. |

## The `parameter` command and the format

| Not built | What there is now | What it would take |
| --- | --- | --- |
| **Dependencies between courses** | A link stays inside its course. Two courses in one repository cannot share a component, so each carries its own copy. | A `[dependencies]` table, as in Cargo: `shared = { path = "../shared" }`, imported as `@shared/components/Listen`. Path dependencies first, then versioned ones and a lockfile. |
| **Versions and publishing** | A course has a name and no version, and is shared as a folder or a repository. | Decided on 2026-12-10, as Go modules do it: a course is a Git repository or a folder in one, a version is a Git tag such as `v1.3.0`, and publishing is pushing the tag. There is no `version` in `parameter.toml` and no registry to publish to. Three conventions are decided with it, as Go has them. A course in a folder of its repository is tagged with the folder as a prefix: `examples/intervals/v1.2.0`. A `v0` version promises nothing, and from `v1` a release drops a learner's progress only in a new major version. A course with no tags is followed at its default branch. A course is identified by its source, and `parameter.lock` records what became of moved topics. What it takes is `parameter add` and `parameter update`, which fetch a course and its tags and move a learner to a new version, recording the commit each tag pointed to, and `parameter diff v1.2.0..v1.3.0`, which reads the history between two tags to say what a release does to learners and so whether it is a patch, minor, or major version. |
| **A minimum version of the tool** | A course says its `format`, and a tool refuses any other. | A key that says which `parameter` a course needs, like Cargo's `rust-version`. |
| **Installing the command from a registry** | `cargo install --path crates/parameter-cli`, from this repository. | Publishing the crates, so that `cargo install parameter-cli` works anywhere, and prebuilt binaries. |
| **Bringing `parameter.d.ts` up to date** | `parameter init` writes it once. An older course keeps the copy it was given. | A command that writes the current one, or `parameter check` noticing that it is old. |
| **Workspaces** | A folder of courses is checked together, by `parameter` finding them. Courses share nothing else. | A `[workspace]` table, as in Cargo, when there are dependencies and shared settings to share. Format 5 had one, and it was dropped until it earns its place. |
| **One compiler, in Rust** | MDX is compiled by the MDX project's JavaScript compiler: in the page in the app, and in Node for `parameter check`. Components are compiled and every import is linked in Rust. A player other than this app needs both halves. | Decided on 2026-12-10: the whole build in Rust, as one library a player embeds, with no Node. It takes an MDX compiler in Rust and porting what `packages/course/mdx.ts` adds: GitHub's Markdown, the TOML header as frontmatter, and the link rule. [Builder](/course/builder/) says why `mdxjs` is not used today. |
| **Exports** | A course is its source, and there is no built form of it. Nothing writes a course for a system that cannot read the source. | Commands that write a course in another form, such as static HTML to read or print, or a package for a learning management system. Each is the tool's, and none is part of the standard. |
| **A formatter** | Headers and MDX are written by hand, and nothing makes them consistent. | `parameter fmt`. |
| **Watching a course while it is written** | `parameter check` is run by hand. | `parameter check --watch`, and a server that shows a lesson as it is saved. |

## Scheduling

| Not built | What there is now | What it would take |
| --- | --- | --- |
| **Fitting FSRS to the learner** | FSRS's default parameters, an average over many people. A stress test shows a learner who differs from them is [reviewed late](/study/scheduling/#what-the-scheduler-cannot-see). | Running the FSRS optimizer over the attempt log, which is already in the form it reads, and keeping the result beside the log. |
| **A probe that does not write an attempt** | Every line in the log updates a memory. A locked topic is never shown, so a `requires` edge that is not needed cannot be found from the log. | A rated record that is kept apart from the log, so an edge can be tested without teaching the topic. |
| **Review credit between topics** | A topic is reviewed by its own questions only, however much later topics use it. | A study tool working it out from `requires`, or an edge that says a topic exercises another. Format 5 had `practice` edges, dropped because they made courses harder to write. |
| **Using all of a result** | This scheduler grades a result by whether it passed, and by effort when a log line has it. The score beyond passing and the duration are kept in the log and not used. A `choice` question that can be guessed counts as much as a typed answer. | Grading from the score and the duration, discounting a guessable question, and checking against learners' logs that it predicts recall better. |
| **Asking the learner how hard an answer felt** | The app never asks, so its log has no `effort`, and a passed answer is always Good. A question cannot report effort: it is the player's to ask. | An optional Hard and Easy after a verdict, if learners find it worth the extra key. |
| **A cap on new topics in a session** | A due review comes before a new topic, and that is the only brake. | A limit the person sets, next to the retention target. |

## The app

| Not built | What there is now | What it would take |
| --- | --- | --- |
| **Live preview while writing** | The author opens the course again from **Courses** to see a change. | Watching the folder and rebuilding the files that changed. |
| **Keeping a build between runs** | The course is built each time it is opened. This is fast for the sizes that exist: see [How long things take](/study/app/#how-long-things-take). | A cache on disk keyed by the contents of each file. It matters only for a course with thousands of files. |
| **A packaged release** | The app is run from this repository with `npm run tauri dev`. A release build has not been tested. | Building and signing it, and checking that the bundled example courses open. |
