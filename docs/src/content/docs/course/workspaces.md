---
title: Several courses in one repository
description: Workspaces - one repository, several courses, values they share, and commands that work on all of them.
---

A workspace is a folder whose `parameter.toml` has a `[workspace]` table. Its `members` say which folders below it are courses. A command run at its root works on every member. This is a Cargo workspace, with courses in place of crates.

```
parameter.toml                 the workspace
courses/
  intervals/
    parameter.toml             a course
    src/
  harmony/
    parameter.toml             a course
    src/
```

```toml
# parameter.toml at the root
[workspace]
members = ["courses/*"]

[workspace.course]
format = 4
authors = ["Sam"]
license = "CC-BY-4.0"
```

## Members and shared values

`members` lists folders, relative to the workspace. A `*` matches any run of characters in one folder name, so `courses/*` is every course in `courses/`. A folder a `*` finds that is not a course, such as `courses/shared/`, is passed over.

```toml
# courses/intervals/parameter.toml
[course]
name = "someone/intervals"
title = "Intervals"
format.workspace = true
license.workspace = true
authors = ["Sam", "A guest author"]
```

`[workspace.course]` holds values members can take instead of repeating them. A member takes one with `key.workspace = true`, as `intervals` does here with `format` and `license`, and keeps any value it gives itself, as it does with `authors`. Four keys can be shared: `format`, `authors`, `license`, and `repository`. A course's name, title, and description are always its own.

A workspace's root can be a course too, with a `[course]` table beside `[workspace]`.

[Course format 4](/spec/course-format/#workspace) has the exact rules.

## Commands in a workspace

At the root, a command works on every member:

```
parameter check              every course
parameter build --out dist   every course, each into dist/<short name>
parameter list               the courses, their titles, and their sizes
```

Inside a member, it works on that member. `--workspace` takes every member from there, and `--course <name>` picks members from anywhere in the workspace. [The parameter command](/course/cli/#where-a-command-works) has the whole rule.

`parameter new courses/harmony` inside a workspace says whether the workspace's `members` take in the new folder.

## Each course stays on its own

A course in a workspace is still a whole course. Its links stay inside its own folder, and it can be moved out of the workspace, or published alone, without changing a file in it beyond the values it took from `[workspace.course]`.

So two courses cannot share a component by reaching into each other's folders. Sharing between courses is meant to go through a declared dependency, the way it does in Cargo. That is not built yet, and is on [Limits and what is next](/limits/).
