---
title: Components and media
description: Linking to components, snippets, images, sound, video, stylesheets, and data, how a component is styled, and the parameter module it uses to report a rating and read the keyboard.
---

The body of a lesson or a question is MDX, so it can import a React component and use it beside the text. This page covers what a body can link to, and what the app gives a component.

```mdx
import Balance from "./Balance"
import BothSides from "@course/snippets/both-sides.mdx"

![A balance with a pan on each side, level](scale.svg)

<Balance left="x + 5" right="2 + 5" />

<BothSides />
```

## Links

A file links to another file the ordinary way.

| Written as | Leads to |
| --- | --- |
| `./Balance`, `scale.svg` | a file beside the file the link is written in |
| `../Balance`, `../../Balance` | a file further up |
| `@course/components/Listen` | a file from the course's source folder, `src/`, wherever the link is written |
| `parameter` | what the app provides to a course |
| `react` | React, which the app provides |

A link is a path on disk, with its numbers: `../../01-foundations/02-equality/Balance`. It is not a topic name. For something more than one topic uses, `@course/` keeps the link the same when a folder is renumbered.

Two limits. A link stays inside the course folder and does not enter a hidden folder. And nothing else can be imported: there are no packages to install, so a course is only its own folder. A course that needs a library carries the library's code as its own files.

## What a link can lead to

- **A component**: a `.tsx`, `.ts`, `.jsx`, or `.js` file, written for React. The extension may be left off. A component may import other components by the same rules, with `import` or with `import()`. An `import()` names its file as a plain string, so the build can follow it.
- **A snippet**: another `.mdx` file, used like a component. The extension is written. It can be called anything but `topic.mdx` and `question.mdx`, and it can sit anywhere.
- **An image**: shown with Markdown's image syntax, `![description](file)`. Write a description between the square brackets. An image without one is a warning.
- **A sound, a video, or any other media file**: imported, which gives its address. See [Sound and video](#sound-and-video).
- **A stylesheet**: a `.css` file, imported for what it does: `import "./Chart.css"`. See [Styling](#styling).
- **Data**: a `.json` file. Its default export is the value: `import points from "./points.json"`.

## Sound and video

Import the file and give it to the ordinary tag. This is how an MDX site does it, and the tag takes every attribute it takes on a web page.

```mdx
import fifth from "./fifth.mp3"
import demo from "@course/media/demo.mp4"

<audio controls src={fifth} />

<video controls src={demo} width="480" />
```

The import gives the file's address, so the same works for an image a component needs: `import scale from "./scale.svg"`, then `<img src={scale} alt="A balance" />`.

A path written straight into a tag, `<audio src="./fifth.mp3" />`, is an error. The app cannot follow a path it was not given through an import or a Markdown image. Markdown's image syntax is for images only, and a sound or a video there is an error too.

## Styling

A component is drawn on the app's page, inside a lesson or a prompt. It starts out looking like the app, and a course changes what it needs to.

**Plain elements are already styled.** A `<button>`, a text `<input>`, a `<select>`, a `<textarea>`, a `<kbd>`, a `<table>`, an `<audio>`, and a `<video>` look like the app's own with no class on them. Text takes the lesson's font and colour.

**The app's look is in these variables.** Use them so a component matches the app and keeps matching it.

| Variable | What it is |
| --- | --- |
| `--parameter-ink` | The colour of text, and of a filled button. |
| `--parameter-bg` | The page behind everything. |
| `--parameter-muted` | Quieter text, such as a caption. |
| `--parameter-faint` | The quietest text, such as a placeholder. |
| `--parameter-line` | A border or a rule. |
| `--parameter-wash` | A light fill, such as a picked option or a code span. |
| `--parameter-serif`, `--parameter-sans`, `--parameter-mono` | The font of a lesson, of labels and buttons, and of code. |
| `--parameter-radius` | The corner of a card-like box. |
| `--parameter-gap` | The space between items in a list of options. |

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

The variables above and the look of plain elements are what a course can rely on. The app's own class names are not: they may change, so a course does not use them. A stylesheet cannot name another file, so a `url()` to a course file and an `@import` are errors.

## The `parameter` module

A component imports three things from `parameter`.

| Name | What it is |
| --- | --- |
| `Rating` | `Rating.Again`, `Rating.Hard`, `Rating.Good`, `Rating.Easy`: the numbers 1 through 4. |
| `useAttempt()` | `submit(rating)` reports how the question went. It counts once, and only for the question on screen. `done` is true once the question has been answered, and always true in a lesson, where nothing is rated. |
| `useKeys(handler)` | The handler gets each key press while this component's card is the current one, before the app's own shortcuts. Returning true takes the key. Typing in a text field is never passed on. |

The one description of the module is `packages/course/parameter.d.ts` in this repository. The same file tells an editor what importing a stylesheet or a media file gives.

A component that reports a rating belongs in a question whose check is [`custom`](/course/topics-and-questions/#question-file):

```tsx
import { Rating, useAttempt, useKeys } from "parameter"

export default function Pick({ options, answer }) {
  const { submit, done } = useAttempt()
  const pick = (option) => submit(option === answer ? Rating.Good : Rating.Again)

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

The pointer and the trackpad need nothing from `parameter`. A component is part of the page, and gets those events on its own elements.

A component can use state and effects as in any React app. It gets the app's copy of React, so a course does not carry its own.

A component that throws while it is shown is reported on its own card, and the session goes on.

`parameter check` renders every lesson and question once in Node, where there is no window. A component that reaches for `window`, `document`, or `AudioContext` while it renders fails that check. Reach for them in an event handler or an effect, as `examples/intervals/components/Listen.tsx` does.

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
