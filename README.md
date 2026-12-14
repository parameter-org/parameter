# Parameter

Parameter is an open standard for courses, and the tools for writing them. A course is a folder of lessons and questions, written in an open format, checked like code, versioned with Git, and shared like software. Any player can show it, and a learner's log, every answer they gave and every lesson they read, moves with them from one player to another.

This repository is the standard and its reference tools. [Para](https://github.com/parameter-org/para), a desktop player that spaces reviews so each topic comes back just before it would be forgotten, is built on it in a repository of its own.

## The standard

- [Course](docs/src/content/docs/spec/course.md): the folder, the manifest, topics and questions, `requires`, what a check observes, the body's dialect, links, the lock file, and what is an error.
- [Player](docs/src/content/docs/spec/player.md): what every player gives a course, the `parameter` module among it, and how it shows and loads one.
- [Log](docs/src/content/docs/spec/log.md): every answer a learner has given and every lesson they were shown, in every course, shared by every player, and how it joins a course as it is now.
- [The conformance suite](conformance/README.md): cases any implementation can run.

How a player chooses the next question, and everything else about how it looks and behaves, is its own.

## A course

A course is a folder with a `parameter.toml`, which gives its source and title, a `src/` folder, which is the course, and a `parameter.lock`, which records where moved topics went. The source names the course by the address it is fetched from, as a Go module's path does: `github.com/someone/music`. In `src/`, a topic is a folder that holds `topic.mdx`, and a question is a folder inside it that holds `question.mdx`.

```
parameter.toml                      [course] source, title, parameter
parameter.lock                      the history of the topics' names, written by `parameter lock`
src/
  components/                       shared components
  01-foundations/                   a group
    02-equality/                    a topic: foundations/equality
      topic.mdx                     header, then the lesson
      01-what-stays/
        question.mdx                a question
```

```mdx
import { Input } from "parameter"

A note is 440 Hz. What frequency is a perfect fifth higher?

<Input answer={["660", "660 Hz"]} />
```

## The `parameter` command

```
cargo install --path crates/parameter-cli    once: installs `parameter`

parameter init music-theory     a new course that passes every check
parameter check                 the folder, the headers, the types, then build every lesson
parameter lock                  after moving topics, record where they went, so learners keep their progress
parameter list                  the courses below a folder
```

Rendering lessons needs Node 20 or later; the command builds everything else itself. [Your first course](docs/src/content/docs/course/first-course.md) writes one from nothing, and [the parameter command](docs/src/content/docs/course/cli.md) describes every command.

## The crates

| Crate | What it is |
| --- | --- |
| `parameter-course` | Reads and checks a course. Light: no JavaScript compiler. |
| `parameter-compiler` | The builder: compiles a course's lessons with Sätteri and its components with oxc, and links them into modules a page can load. |
| `parameter-log` | Finds a learner's log, writes answers and lessons to it, merges its files, and joins a course's lines to the course as it is now. |
| `parameter-cli` | The `parameter` command. |

## Checks

```
cargo test --workspace          every crate, and the conformance suite
npm run check                   the types of packages/types
npm run lint                    formatting and lint
npm run check:courses           `parameter check` from this repository, on the folder you are in
```

`npm run docs` serves the docs site in `docs/`. [AGENTS.md](AGENTS.md) maps the repository and says which page holds which rule, for anyone changing it.

## Licence

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT licence](LICENSE-MIT), at your option. A contribution you submit for inclusion is licensed the same way, with no other terms.
