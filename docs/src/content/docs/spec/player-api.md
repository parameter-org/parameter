---
title: Player API 5
description: The specification of what a player gives a course - the parameter module, React, and how a body is shown and styled.
---

A **player** is a program that shows a course to a learner: [Para](https://github.com/parameter-org/para), or any other. This is the specification of what a player gives a course, version 5. A component written against it works in any player that provides it. [Course format 7](/spec/course-format/) courses are written against Player API 5.

## What a player provides

A course imports exactly three modules from its player, by these names:

| Module | Is |
| --- | --- |
| `react` | React 19. A course's components and the player share this one copy. |
| `react/jsx-runtime` | React's JSX runtime. Compiled MDX and compiled components import it. A course never imports it by hand. |
| `parameter` | The module below. |

## The `parameter` module

[`@parameter-org/types`](https://github.com/parameter-org/parameter/tree/main/packages/types) is the one description of it, in TypeScript: `packages/types/index.d.ts`. Its major version is this API's, so version 5 is Player API 5. A course made by `parameter init` installs it for an editor, and a player checks its own module against it.

| Export | Is |
| --- | --- |
| `useAttempt()` | A React hook. Returns `{ submit, done }`. |
| `Result` | A type: what `submit` takes. |
| `useKeys(handler)` | A React hook. Gives the component the keyboard. |

### `useAttempt()`

- `submit(result)` reports the [result](/spec/course-format/#6-results-and-grading) of the question that is on screen. The player takes the first report for that question and ignores any other. In a lesson, where nothing is answered, it does nothing.

`result` is an object:

| Field | Is |
| --- | --- |
| `score` | Required. A number from 0 to 1. A component that only knows right from wrong gives 0 or 1. One that gives partial credit gives the fraction. |
| `response` | Optional. What the learner did, as text: the option they picked, the value they set. |

```tsx
submit({ score: right ? 1 : 0, response: picked })
submit({ score: 0.75, response: "3 of 4 forces drawn" })
```

A component does not say whether the answer passed. The player works that out from the score and the question's `pass` mark, which is the author's to set in the question's header.
- `done` is `true` once the question on screen has been answered, by any means, and is always `true` in a lesson.

A [`custom`](/spec/course-format/#question-header) question's result is what its component submits. A player does not offer to show the answer of a `custom` question, since the component holds it.

### `useKeys(handler)`

The player calls `handler(event)` with each `keydown` while the card that holds the component is the current one, before the player acts on the key itself. Returning `true` takes the key: the player does nothing more with it. Returning anything else leaves the key to the player.

A key typed into a text field, and a key pressed with Ctrl or Cmd held, is never passed to a handler.

## Showing a body

A built lesson or prompt is a module whose default export is a React component that takes no props. A player renders it inside a card.

- **Errors.** A body that throws while it renders is reported on its own card, and the session goes on.
- **Markdown images.** A Markdown image's address is relative to the body's own file, and a player resolves it that way.
- **Links.** A link in a body leads to the web. A player opens it outside itself, in a browser, and never navigates away from the session. A player may enforce this for links a component draws too.
- **Stylesheets.** A stylesheet a component imports is applied to the whole page, once.
- **The pointer.** A component gets the pointer and touch on its own elements, with nothing in between.

## Styling

A component can rely on these and on nothing else of the player's look. A player's own class names are not part of the API.

**Variables.** A player defines these CSS custom properties on the page:

| Variable | Is |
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

**Plain elements.** Inside a body, a player styles these with no class on them, to match itself: `button`, a text `input`, `select`, `textarea`, `kbd`, `table`, `audio`, and `video`. It styles them weakly, so that a course's own stylesheet wins.

## Rendering where there is no page

A checker renders every body once with no learner, as `parameter check` does in Node. Its `parameter` module reports a question that has not been answered, `done` false, and a keyboard nobody presses. So a component that reaches for `window`, `document`, or an `AudioContext` while it renders fails the check: it does that in an event handler or an effect instead.

## Loading a course

A player loads a course from its source: the folder that [Course format 7](/spec/course-format/) describes, as a Git checkout or any copy of one. There is no built form of a course in the standard. How a player compiles the MDX and the components, and how it serves the modules, is its own, so long as every body it shows behaves as this page says.

## Versions

This is Player API 5. Adding an export, a variable, or a field is a change within version 5. Removing or changing one is version 6, and a course format that needs it says so.

| Version | Changed |
| --- | --- |
| 5 | There is no built course: `parameter build`'s folder and `course.json` are no longer part of the standard. A player loads a course from its source. The `parameter` module is unchanged. |
| 4 | `submit` takes a score and a response, and no `effort`. In `course.json`, a question's check fields are on the question as in its header, topics are listed in course order with no `order`, and there are no `name`, `authors`, `license`, or `repository`. It has `moved`, the course's history. |
| 3 | `course.json` has no `practice` and no `aliases`, which format 6 dropped. The `parameter` module is unchanged. |
| 2 | `submit(result)`, with a score, in place of version 1's `submit(rating)` and its four grades. |
