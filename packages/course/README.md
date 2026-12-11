# packages/course

The JavaScript half of the course side. The Rust half is `crates/parameter-course`, `crates/parameter-compiler`, and `crates/parameter-cli`.

| File | What it is |
| --- | --- |
| `mdx.ts` | The one MDX setup: TOML front matter, GitHub's Markdown, and the rule that a link leads to the web. The app compiles with it, and so does the `parameter` command. |
| `toolkit.ts` | The JavaScript half of the `parameter` command: compiling MDX, and rendering built lessons once in Node. |
| `build-cli-assets.mjs` | `npm run build:cli-assets`: bundles `toolkit.ts`, with the MDX compiler and React, into `crates/parameter-cli/assets/toolkit.mjs`, and copies `parameter.d.ts` beside it. The binary carries both. |
| `parameter.d.ts` | The one description of the `parameter` module a course imports, and of what importing a stylesheet or a media file gives. `parameter init` writes it into each new course. |

Nothing here knows about a learner, a log, or a schedule. The app imports from this folder, and nothing here imports from the app.

After changing `mdx.ts`, `toolkit.ts`, or `parameter.d.ts`, run `npm run build:cli-assets` and commit what it writes. CI fails when the committed assets differ.
