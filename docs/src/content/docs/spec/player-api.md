---
title: Player API 4
description: The specification of what a player gives a course - the parameter module, React, how a body is shown and styled - and of a built course, which a player loads.
---

A **player** is a program that shows a course to a learner: the Parameter app, or any other. This is the specification of what a player gives a course, version 4. A component written against it works in any player that provides it. [Course format 7](/spec/course-format/) courses are written against Player API 4.

## What a player provides

A course imports exactly three modules from its player, by these names:

| Module | Is |
| --- | --- |
| `react` | React 19. A course's components and the player share this one copy. |
| `react/jsx-runtime` | React's JSX runtime. Compiled MDX and compiled components import it. A course never imports it by hand. |
| `parameter` | The module below. |

## The `parameter` module

`parameter.d.ts` is the one description of it, in TypeScript. `parameter new` writes it into a course for an editor.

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

## A built course

A **built course** is a course as a folder of standard JavaScript modules, which a player can load from a web server or from disk. `parameter build` writes one.

```
course.json                                 the description
src/02-solving/01-one-step/topic.mdx.js     a lesson
src/02-solving/01-one-step/01-undo-adding/question.mdx.js
src/01-foundations/02-equality/Balance.tsx.js
src/01-foundations/02-equality/scale.svg    every media file in the source folder
```

- **Modules.** Every course file a body can load is a module at its course path with `.js` added. A module imports another course module by a relative path.
- **Player modules.** It imports `react`, `react/jsx-runtime`, and `parameter` by those bare names. A player maps them to its own copies, in a browser with an import map.
- **Stylesheets and data.** A stylesheet's module applies its rules when it is loaded. A data file's module has the value as its default export.
- **Media.** Every image, sound, and video in the source folder is copied to its course path. One that a script imports also has a module, whose default export is the file's absolute address, worked out from `import.meta.url`.

### `course.json`

A JSON object:

| Field | Is |
| --- | --- |
| `format` | `7`. |
| `title`, `description` | From the manifest. `description` is `""` when the manifest has none. |
| `topics` | Every topic, in the course's [order](/spec/course-format/#order). |
| `moved` | The course's [history](/spec/course-format/#9-history-parameterlock), oldest first: each record's `from` and `to`, so a player can join old answers. Empty when the course has no `parameter.lock`. |

Each topic:

| Field | Is |
| --- | --- |
| `name`, `title`, `requires` | As in the course. |
| `lesson` | The path of the lesson's module, or `null` when the lesson is empty. |
| `questions` | The topic's questions, in order. |

Each question:

| Field | Is |
| --- | --- |
| `name` | The question's name. |
| `prompt` | The path of the prompt's module. |
| `kind` | As in the header, with that kind's fields beside it: `exact` with `accept`, `choice` with `choices` and `answer`, `self` with `criterion`, or `custom` alone. |
| `pass` | The pass mark, `1` when the header does not set it. |

The answer keys are in `course.json`, because a player grades with them. A built course is the author's whole course, and nothing in it is hidden from whoever has the folder.

## Versions

This is Player API 4. Adding an export, a variable, or a field is a change within version 4. Removing or changing one is version 5, and a course format that needs it says so.

| Version | Changed |
| --- | --- |
| 4 | `submit` takes a score and a response, and no `effort`. In `course.json`, a question's check fields are on the question as in its header, topics are listed in course order with no `order`, and there are no `name`, `authors`, `license`, or `repository`. It has `moved`, the course's history. |
| 3 | `course.json` has no `practice` and no `aliases`, which format 6 dropped. The `parameter` module is unchanged. |
| 2 | `submit(result)`, with a score, in place of version 1's `submit(rating)` and its four grades. |
