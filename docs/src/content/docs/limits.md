---
title: Limits and what is next
description: What the Parameter standard and its tools do not do, in one list, with what each would take.
---

Everything on this page is not built. Other pages link here instead of saying "not yet" themselves. What Para, a player, does not do is on [its own list](https://github.com/parameter-org/para/blob/main/docs/limits.md).

## Courses

| Not built | What there is now | What it would take |
| --- | --- | --- |
| **Opening a course from a link** | A course is a folder on disk. Someone who wants a course from a repository clones it. | `parameter add <url>`, and a player's own way to open one, cloning the repository into the player's own data folder, with a prompt before a course's code is first run. |
| **Packages** | A course imports its own files, `parameter`, and `react`. A course that needs a library carries the code. | An install step, which the format avoids on purpose. |
| **A stylesheet that names a file, and scoped class names** | A stylesheet's rules apply to the whole page, so a course prefixes its class names. A `url()` to a course file and an `@import` are errors. | Rewriting the addresses in a stylesheet, and CSS modules. |
| **Maths and code highlighting** | A lesson shows them as plain text, or with a component the course brings. | Sätteri, the MDX compiler, reads maths already: turning it on is a change to the course format, with compile cases. Highlighting would be a Sätteri plugin. |
| **Settings for a group** | A group is a folder and nothing more. It has no title of its own. | A file such as `group.toml`. |
| **Composing two courses** | Topic names are local to one course. Nothing lets one course require a topic of another. | Dependencies, below, and topic names that include the course. |

## The `parameter` command and the format

| Not built | What there is now | What it would take |
| --- | --- | --- |
| **Dependencies between courses** | A link stays inside its course. Two courses in one repository cannot share a component, so each carries its own copy. | A `[dependencies]` table, as in Cargo: `shared = { path = "../shared" }`, imported as `@shared/components/Listen`. Path dependencies first, then versioned ones and a lockfile. |
| **Versions and publishing** | A course is shared as a folder or a repository, and identified by its source. A player records in the log the commit it studied, but nothing fetches a course at a version. | Decided on 2026-12-10, as Go modules do it: a course is a Git repository or a folder in one, a version is a Git tag such as `v1.3.0`, and publishing is pushing the tag. There is no `version` in `parameter.toml` and no registry to publish to. Three conventions are decided with it, as Go has them. A course in a folder of its repository is tagged with the folder as a prefix: `examples/intervals/v1.2.0`. A `v0` version promises nothing, and from `v1` a release drops a learner's progress only in a new major version. A course with no tags is followed at its default branch. What it takes is `parameter add` and `parameter update`, which fetch a course and its tags and move a learner to a new version, recording the commit each tag pointed to, and `parameter diff v1.2.0..v1.3.0`, which reads the history between two tags to say what a release does to learners and so whether it is a patch, minor, or major version. |
| **Installing the command from a registry** | `cargo install --path crates/parameter-cli`, from this repository. | Publishing the crates, so that `cargo install parameter-cli` works anywhere, and prebuilt binaries. |
| **Types on npm** | `@parameter-org/types` installs from a file on the repository's releases. | Publishing it to npm, under the `@parameter-org` organisation. |
| **Workspaces** | A folder of courses is checked together, by `parameter` finding them. Courses share nothing else. | A `[workspace]` table, as in Cargo, when there are dependencies and shared settings to share. An early draft had one, and it was dropped until it earns its place. |
| **Exports** | A course is its source, and there is no built form of it. Nothing writes a course for a system that cannot read the source. | Commands that write a course in another form, such as static HTML to read or print, or a package for a learning management system. Each is the tool's, and none is part of the standard. |
| **A formatter** | Headers and MDX are written by hand, and nothing makes them consistent. | `parameter fmt`. |
| **Watching a course while it is written** | `parameter check` is run by hand. | `parameter check --watch`, and a server that shows a lesson as it is saved. |

## The log

| Not built | What there is now | What it would take |
| --- | --- | --- |
| **More kinds of line** | The log has answers, the lessons that were shown, and retractions. Revealing an answer without trying writes nothing. | A new `kind` for each, such as `reveal`; readers already pass over kinds they do not know, so one can be added in a minor version. |
| **Combining old files** | Each player session writes a file of its own, so a log grows by a file or two a day. | A way for a device to combine its own closed files from past months into one, as `git gc` packs objects. Readers would not notice, since a line counts once. |
| **Syncing without a sync tool** | A learner keeps the log on several devices by putting its folder where Dropbox, iCloud Drive, or Git keeps it. | A small optional protocol to send lines between devices, as a separate specification. The log's format would not change. |
| **Erasing a course's history** | A retraction leaves a line out; the line stays in its file. | A command that rewrites the files without a course's lines, for a learner who wants them gone. |
| **Sending answers to a learning management system** | The log is the learner's and stays on their devices. | An export to xAPI statements, which such systems read, made only when the learner asks. |

