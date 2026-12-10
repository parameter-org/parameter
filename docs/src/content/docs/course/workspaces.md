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

## `members`

A list of folders, relative to the workspace. A part of a path may use `*` for any run of characters: `courses/*` is every folder in `courses/`.

- A folder that a `*` pattern finds and that holds no course, such as `courses/shared/`, is passed over.
- A folder named without a `*` must be a course, and is an error otherwise.
- Members are taken in path order.

A workspace's root can also be a course: give its `parameter.toml` a `[course]` table as well. It is then a member too.

## Values the members share

`[workspace.course]` holds values that members can take instead of repeating them. A member takes one with `key.workspace = true`:

```toml
# courses/intervals/parameter.toml
[course]
name = "someone/intervals"
title = "Intervals"
format.workspace = true
license.workspace = true
authors = ["Sam", "A guest author"]
```

Four keys can be shared: `format`, `authors`, `license`, and `repository`. A member that gives a value of its own, as `authors` does above, keeps it. A member that asks for a value the workspace does not set is an error. Names, titles, and descriptions are each course's own and are never shared.

A course finds its workspace by walking up from its folder to the first workspace whose `members` include it.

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
