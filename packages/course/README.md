# packages/course

The JavaScript half of the `parameter` command. The Rust half is `crates/parameter-course`, `crates/parameter-compiler`, and `crates/parameter-cli`.

| File | What it is |
| --- | --- |
| `toolkit.ts` | Renders each built lesson and prompt once in Node, for `parameter check`, and returns its HTML. The builder compiles everything; this only renders. |
| `build-cli-assets.mjs` | `npm run build:cli-assets`: bundles `toolkit.ts` with React into `crates/parameter-cli/assets/toolkit.mjs`, which the binary carries. |

Nothing here knows about a learner, a log, or a schedule.

After changing `toolkit.ts`, run `npm run build:cli-assets` and commit what it writes. CI fails when the committed assets differ.
