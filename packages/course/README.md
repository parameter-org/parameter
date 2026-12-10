# packages/course

The JavaScript half of the course side. The Rust half is `crates/parameter-course`.

| File | What it is |
| --- | --- |
| `mdx.ts` | The one MDX setup: TOML front matter, GitHub's Markdown, and the rule that a link leads to the web. The app compiles with it, and so does the check. |
| `check.tsx` | `npm run check:courses -- <course>`: type-checks a course's components, builds it the way the app does, and renders every lesson and question once in Node. |
| `parameter.d.ts` | The one description of the `parameter` module a course imports, and of what importing a stylesheet or a media file gives. A course lists it in its `tsconfig.json`. |

Nothing here knows about a learner, a log, or a schedule. The app imports from this folder, and nothing here imports from the app.
