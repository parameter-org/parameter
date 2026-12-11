# packages/course

The JavaScript half of the `parameter` command, and the description of the `parameter` module. The Rust half is `crates/parameter-course`, `crates/parameter-compiler`, and `crates/parameter-cli`.

| File | What it is |
| --- | --- |
| `toolkit.ts` | Renders each built lesson and prompt once in Node, for `parameter check`, and returns its HTML. The builder compiles everything; this only renders. |
| `build-cli-assets.mjs` | `npm run build:cli-assets`: bundles `toolkit.ts` with React into `crates/parameter-cli/assets/toolkit.mjs`, and copies `parameter.d.ts` beside it. The binary carries both. |
| `parameter.d.ts` | The one description of the `parameter` module a course imports, and of what importing a stylesheet or a media file gives. `parameter init` writes it into each new course. |

Nothing here knows about a learner, a log, or a schedule.

After changing `toolkit.ts` or `parameter.d.ts`, run `npm run build:cli-assets` and commit what it writes. CI fails when the committed assets differ.
