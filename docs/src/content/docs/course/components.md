---
title: Components and media
description: How to use components, images, sound, video, stylesheets, and data in a course, how to style a component, and how a component reports a result.
---

The body of a lesson or a question is MDX, so it can import a React component and use it beside the text. This page shows how. The exact rules are in [Course format 5](/spec/course-format/#7-links) and [Player API 2](/spec/player-api/).

```mdx
import Balance from "./Balance"
import BothSides from "@course/snippets/both-sides.mdx"

![A balance with a pan on each side, level](scale.svg)

<Balance left="x + 5" right="2 + 5" />

<BothSides />
```

## Linking files

A link is an ordinary path from the file it is written in: `./Balance`, `../Balance`, `scale.svg`. `@course/` starts at `src/`, so `@course/components/Listen` is the same wherever it is written. Use it for anything more than one topic uses: renumbering a folder then changes no link. The extension of a component may be left off. [Course format 5](/spec/course-format/#7-links) has the whole rule, and what each kind of file gives.

A course is only its own folder: there are no packages to install. A course that needs a library carries the library's code as its own files.

## Sound and video

Import the file and give it to the ordinary tag. This is how an MDX site does it, and the tag takes every attribute it takes on a web page.

```mdx
import fifth from "./fifth.mp3"
import demo from "@course/media/demo.mp4"

<audio controls src={fifth} />

<video controls src={demo} width="480" />
```

The import gives the file's address, so the same works for an image a component needs: `import scale from "./scale.svg"`, then `<img src={scale} alt="A balance" />`.

Write the import, not a path in the tag: `<audio src="./fifth.mp3" />` is an error, because a player cannot follow a path it was not given through an import. Markdown's image syntax is for images only.

## Styling

A component is drawn on the app's page, inside a lesson or a prompt. It starts out looking like the app, and a course changes what it needs to.

**Plain elements are already styled.** A button, a text field, a table, or a player looks like the app's with no class on it.

**Use the player's variables** for colours, fonts, corners, and spacing, such as `var(--parameter-ink)` and `var(--parameter-radius)`, so a component matches whichever player shows it. [Player API 2](/spec/player-api/#styling) lists them, and they and the plain elements are all a course can rely on.

**A stylesheet is a `.css` file the component imports.** Its rules go on the page once, however many components import it.

```tsx
import "./Chart.css"

export default function Chart() {
  return <div className="chart">…</div>
}
```

```css
.chart {
  border: 1px solid var(--parameter-line);
  border-radius: var(--parameter-radius);
  font-family: var(--parameter-mono);
}
```

A stylesheet's rules apply to the whole page, so start a class name with the component's name, such as `chart` and `chart-axis`. The `style` prop works too, and is enough for a small component.

A player's own class names are not part of the API, so a course does not use them. A stylesheet cannot name another file: import an image in the component and set it with the `style` prop instead.

## Reporting a result

A component in a [`custom`](/spec/course-format/#question-header) question reports what it saw: a score from 0 to 1, and what the learner did. It imports `useAttempt` and `useKeys` from `parameter`, which [Player API 2](/spec/player-api/#the-parameter-module) describes exactly.

```tsx
import { useAttempt, useKeys } from "parameter"

export default function Pick({ options, answer }) {
  const { submit, done } = useAttempt()
  const pick = (option) => submit({ score: option === answer ? 1 : 0, response: option })

  // A digit picks the option in that place.
  useKeys((event) => {
    const option = options[Number(event.key) - 1]
    if (done || !option) return false
    pick(option)
    return true
  })

  return options.map((option) => (
    <button key={option} disabled={done} onClick={() => pick(option)}>
      {option}
    </button>
  ))
}
```

A small component can be written in the prompt itself, as a named export: `export function Tap() { … }`, then `<Tap />`. Do not use `export default` in MDX: it sets a layout for the whole body.

`submit` takes a [result](/spec/course-format/#6-results-and-grading):

- **`score`**: 0 or 1 for right or wrong, or the fraction for partial credit, as in `submit({ score: 0.75 })` for three of four forces drawn right.
- **`response`**: optional. What the learner did, as short text, for the record.
- **`effort`**: optional. `"hard"` or `"easy"`, when the component can tell, from how many tries it took, say.

The component does not decide whether the answer passed. The player compares the score with the question's [`pass` mark](/course/writing/#where-to-set-the-pass-mark), which you set in the question's header.

The pointer and the trackpad need nothing from `parameter`. A component is part of the page, and gets those events on its own elements.

A component should not reach for `window`, `document`, or `AudioContext` while it renders, only in an event handler or an effect. `parameter check` renders every lesson once where there is no window, and a component that does is reported.

## Trust

A component runs with the app's own privileges. A course is code, in the way a browser extension is, and opening a course from someone else means trusting them. The app does not sandbox a course and does not yet ask before it opens one.

## Editor support

A course made by `parameter new` has a `tsconfig.json`, which tells an editor what `@course/` means and that components are React, and a `package.json` that installs TypeScript and React's types. It also has `parameter.d.ts`, the description of the `parameter` module, which `parameter new` writes from the copy the command carries. Without these an editor marks correct components as errors. The example courses in this repository point at `packages/course/parameter.d.ts` instead of a copy.

```json
{
  "compilerOptions": {
    "target": "ES2022",
    "module": "ESNext",
    "moduleResolution": "bundler",
    "lib": ["ES2023", "DOM", "DOM.Iterable"],
    "jsx": "react-jsx",
    "strict": true,
    "noEmit": true,
    "skipLibCheck": true,
    "resolveJsonModule": true,
    "paths": { "@course/*": ["./src/*"] }
  },
  "include": ["src/**/*.ts", "src/**/*.tsx", "parameter.d.ts"]
}
```

The build only removes types and does not check them. [`parameter check`](/course/checking/) does, for a course that has a `tsconfig.json` and TypeScript installed.
