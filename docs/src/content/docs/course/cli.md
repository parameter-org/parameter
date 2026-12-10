---
title: The parameter command
description: Installing parameter, and what new, init, check, lock, build, and list do.
---

`parameter` is the tool for writing courses. It creates a course, checks it, and builds it into a folder a player can load. It never runs a course for a learner: that is the app.

```
parameter new <path>      create a course in a new folder
parameter init [path]     make an existing folder a course
parameter check [path]    check courses
parameter lock [path]     record where moved topics went, in parameter.lock
parameter build [path]    build courses into dist/
parameter list [path]     list the courses below a folder
```

`parameter help <command>` describes each one.

## Installing it

`parameter` is built from the `parameter-cli` crate in this repository. With [Rust](https://rustup.rs) installed, from the root of the repository:

```
cargo install --path crates/parameter-cli
```

That puts `parameter` in `~/.cargo/bin`, which `rustup` adds to the `PATH`. Install it again after pulling changes. To run it without installing, use `cargo run -p parameter-cli --` in place of `parameter`, from the root of the repository.

**Node.** Building and rendering lessons needs [Node](https://nodejs.org) 20 or later, because the MDX compiler is JavaScript. `parameter` carries the compiler and React itself, so nothing from npm is needed. `parameter check --quick` works without Node. To use a Node that is not on the `PATH`, set `PARAMETER_NODE` to its path.

**TypeScript**, for checking the types of a course's components, comes from the course: `npm install` in a course made by `parameter new` installs it.

## Where a command works

Every command finds `parameter.toml` by walking up from the folder it is given, which is the current folder unless you name one. So a command works from anywhere inside a course.

| You are | A command works on |
| --- | --- |
| Inside a course | that course |
| In a folder that is not in a course | every course below it. A course's own folder, hidden folders, and `node_modules` are not searched for more. |

`--course <name>` keeps only the courses whose folder has that name, among the ones found, or whose [source](/spec/course-format/#where-a-course-comes-from) it is. Give it more than once for several. So in a repository with a `courses/` folder, `parameter check --course intervals` from the root checks `courses/intervals`.

## `parameter new`

```
parameter new music-theory
parameter new courses/intervals --title "Intervals"
```

Creates the folder and a small course in it that passes every check. It has two topics, one question of each kind, and a component. The title defaults to the folder's name, in words.

```
parameter.toml        the manifest
parameter.lock        the history of the topics' names, started empty
README.md
.gitignore            dist/ and node_modules/
package.json          TypeScript, for checking the components' types
tsconfig.json         tells an editor what @course/ and parameter mean
parameter.d.ts        the description of the parameter module
src/                  the course
```


## `parameter init`

```
parameter init
parameter init path/to/folder --title "Notes"
```

Makes an existing folder a course. It writes the files of a new course that the folder does not have, and never replaces one, and starts `parameter.lock`. It adds the starter topics only when the folder has no `src/`. A folder that already has a `parameter.toml` is left alone.

## `parameter check`

```
parameter check
parameter check --quick
parameter check --course intervals --format json
```

Finds every problem in a course before a learner meets it, in four steps:

1. **The folder and the headers.** One pass over the course: the manifest, the layout, every header, every link, and the graph. It runs no course code.
2. **Types**, when the course has a `tsconfig.json` and TypeScript is installed in it. Without TypeScript, a note says the types were not checked.
3. **The build.** Every lesson and question is compiled and every import linked, the way the app does it when it opens the course.
4. **A render.** Every lesson and question is rendered once, so a component that throws is found here.

`--locked` makes an out-of-date or missing `parameter.lock` an error, as a release or a CI run should: see [`parameter lock`](#parameter-lock).

Step 1 has to pass for the rest to run, since a course that does not load cannot be built. `--quick` stops after step 2 and needs no Node. [Checking a course](/course/checking/) lists everything each step can report.

## `parameter lock`

```
parameter lock
parameter lock --moved octave=octave-up,octave-factor
parameter lock --removed frame
```

Moving or renaming a topic's folder changes its name. `parameter lock` records what became of every topic that has left the course since it last ran, in [`parameter.lock`](/spec/course-format/#9-history-parameterlock), so a learner's progress follows it. Run it after you move topics around, and commit the file with the course. `parameter check` warns when you have moved something and not run it.

1. **What it can tell, it records.** A topic whose questions all moved to one new topic is that topic, renamed, as when a folder is moved or renamed.
2. **What it cannot tell, it asks.** For a topic that is gone, it asks whether it became another topic, was split into several, or was removed, and suggests the answer its questions point to. With no terminal to ask in, it stops and says which `--moved` or `--removed` to give.
3. **It fixes what pointed at the old names.** Every `requires` that named a topic which moved is changed to what it became: the new name, each part of a split, or nothing for a topic that was removed. It says what it changed.

It needs only the folders, so it runs even when a file in the course has an error, such as the `requires` it is about to fix.

| Flag | Says |
| --- | --- |
| `--moved OLD=NEW` | `OLD` became `NEW`. Give it more than once, or `NEW,NEW`, for a split. |
| `--removed OLD` | `OLD` was removed. Learners lose their progress on it. |

## `parameter build`

```
parameter build
parameter build --out public/courses
```

Writes the course to `dist/` in the course: a standard JavaScript module for every file a lesson can load, every image, sound, and video, and `course.json`, which describes the course. [Builder](/course/builder/#a-built-course) describes the folder. It is what a player that is not this app would load.

The build is written beside its destination and moved into place when it is complete, so a failed build leaves the old one where it was. An existing destination is replaced only when it is empty or is an earlier build. With `--out` and several courses, each goes to a folder of its folder's name inside it.

`build` compiles and links. It does not check types or render. Run `parameter check` for those.

## `parameter list`

```
parameter list
parameter list --format json
```

Lists the course you are in, or every course below the folder: each one's title, folder, and how many topics and questions it has. `--format json` adds each one's [source](/spec/course-format/#where-a-course-comes-from).

## Output

What a person reads goes to stderr. It is in colour when stderr is a terminal, unless `NO_COLOR` is set or `--color never` is given. A problem names the file it is in, from where you are.

`--format json`, on `check` and `list`, prints one JSON value on stdout, for an editor or a script. For `check` it is a list with one entry per course:

```json
[
  {
    "title": "Intervals",
    "source": "github.com/someone/music/intervals",
    "path": "/home/someone/music/intervals",
    "ok": false,
    "diagnostics": [
      {
        "severity": "error",
        "message": "question `octave/factor` has no accepted answer",
        "path": "src/02-octave/02-factor/question.mdx"
      }
    ],
    "notes": []
  }
]
```

## Exit status

| Status | Means |
| --- | --- |
| `0` | Every course is fine. Warnings do not change this. |
| `1` | A course has an error. |
| `2` | The command could not do its work: no `parameter.toml` above or below the folder, no Node for a build, a `--course` name that matches no course, a moved topic `parameter lock` cannot ask about, or a mistake in the command itself. |
