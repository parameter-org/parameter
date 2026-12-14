---
title: Player
description: The specification of a player - what it gives a course, the parameter module, React, and the question elements, how it shows and styles a body, and how it loads a course.
---

A **player** is a program that shows a course to a learner: [Para](https://github.com/parameter-org/para), or any other. This is the specification of what every player gives a course and does with it, in Parameter 0.1. A component written against it works in any player for the same version. What a player chooses for itself, such as which question comes next, its keys, and its look, is not here.

## What a player provides

A course imports exactly three modules from its player, by these names:

| Module | Is |
| --- | --- |
| `react` | React 19. A course's components and the player share this one copy. A player moves to a new major version of React only with a new major version of Parameter, since a component written for one may not run on the next. |
| `react/jsx-runtime` | React's JSX runtime. Compiled MDX and compiled components import it. A course never imports it by hand. |
| `parameter` | The module below. |

## The `parameter` module

[`@parameter-org/types`](https://github.com/parameter-org/parameter/tree/main/packages/types) is the one description of it, in TypeScript: `packages/types/index.d.ts`. It is versioned with the rest of Parameter: version 0.1.0 is this page as Parameter 0.1 has it. A course made by `parameter init` installs it for an editor, and a player checks its own module against it.

| Export | Is |
| --- | --- |
| `useQuestion()` | A React hook. Returns `{ answer, answered }`: the question on screen, as a component in it sees it. |
| `Result` | A type: what `answer` takes. |
| `useKeys(handler)` | A React hook. Gives the component the keyboard. |
| `Choice`, `Option`, `Input` | The question elements. A question's own file imports them, and [the course format](/spec/course/#answering-a-question) says how it writes them. |

### `useQuestion()`

- `answer(result)` answers the question that is on screen with a [result](/spec/course/#6-results-and-grading). The player takes the first answer to that question and ignores any other. In a lesson, where nothing is asked, it does nothing.

`result` is an object:

| Field | Is |
| --- | --- |
| `score` | Required. A number from 0 to 1. A component that only knows right from wrong gives 0 or 1. One that gives partial credit gives the fraction. |
| `response` | Optional. What the learner did, as text: the option they picked, the value they set. |

```tsx
answer({ score: right ? 1 : 0, response: picked })
answer({ score: 0.75, response: "3 of 4 forces drawn" })
```

A component does not say whether the answer passed. The player works that out from the score and the question's `pass` mark, which is the author's to set in the question's header.
- `answered` is `true` once the question on screen has been answered, by any means, and is always `true` in a lesson.

A question answered by a component has the result the component answers with. A player does not offer to show the answer of such a question, since the component holds it.

### `useKeys(handler)`

The player calls `handler(event)` with each `keydown` while the card that holds the component is the current one, before the player acts on the key itself. A handler takes the key the way any page does, with `event.preventDefault()`: the player then does nothing more with it. A key whose default was not prevented is the player's. A key already prevented, such as by a control the learner is in, reaches no handler.

A key typed into a text field, and a key pressed with Ctrl or Cmd held, is never passed to a handler.

## The question elements

`Choice`, `Option`, and `Input` are exports of the `parameter` module, which a question's own file imports. [The course format](/spec/course/#answering-a-question) says how a course writes them and how each is graded. What they look like is the player's, and these are what they do:

- **`<Choice>`** draws its options, in the order they are written, for the learner to pick one. Each `<Option>`'s children are drawn as they are written, images, paragraphs, and components included, and the whole option is what is picked. A control inside an option, such as a component's button that plays a sound, works without picking it. Picking one answers the question with that option, by its place, from 0.
- **`<Input>`** draws a text field where it is written: in a sentence, or on its own line. Submitting non-empty text answers the question with it.
- **Once the question is answered,** the player shows the right answer beside the learner's, whether they passed or not: it marks the option that is `correct`, or shows the first of `answer`.

`correct` and `answer` are props, so a player could read them in the page. A player grades from the file, as the course format says, and not from what the page sends it.

## Showing a body

A built lesson or prompt is a module whose default export is a React component that takes no props. A player renders it inside a card.

- **Errors.** A body that throws while it renders is reported on its own card, and the session goes on.
- **Markdown images.** A Markdown image of a course file is an import of the file, as the course format says, so a player serves it like any media a component imports, and resolves no path itself.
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
| `--parameter-text` | The size of a body's text, for a component whose words should match it. |

**Type.** A player sets a lesson and a question's prompt alike: the same text size, line height, and headings, so a topic and its questions read as one. Its scale is its own. The default, which Para uses, follows [Starlight](https://starlight.astro.build)'s:

| Text | Size | Line height |
| --- | --- | --- |
| Body | `1rem`, which is `--parameter-text` | 1.75 |
| `#` to `######` | `2.1875`, `1.8125`, `1.5`, `1.25`, `1.125`, and `1rem`, and in a window at least `50em` wide, the first four one step up: `2.625`, `2.1875`, `1.8125`, and `1.5rem` | 1.2, weight 600 |
| Code | `0.875em` | as the text around it |

Blocks are `1rem` apart, and a heading after anything but a heading has `1.5em` above it.

**Plain elements.** Inside a body, a player styles these with no class on them, to match itself: `button`, a text `input`, `select`, `textarea`, `kbd`, `table`, `audio`, and `video`. It styles them weakly, so that a course's own stylesheet wins.

## Rendering where there is no page

A player may render a body where there is no page, such as on a server or in a test, before it is shown. So a component reaches for `window`, `document`, or an `AudioContext` in an event handler or an effect, and not while it renders.

## Conformance

`conformance/player/` is a course that checks a player against this page. Open it in the player: each lesson checks itself as it is shown, each question asks for one thing and then checks it, and every line says `pass` when the player does what this page says. Each check carries `data-conformance`, so a player's own tests can look for a `fail`.

## Loading a course

A player loads a course from its files: the folder that [the course format](/spec/course/) describes, as a Git checkout or any copy of one. There is no built form of a course in the standard. How a player compiles the MDX and the components, and how it serves the modules, is its own, so long as every body it shows behaves as this page says.

## Versions

Every specification here is part of one version of Parameter, written in the course's `parameter.toml`. [Versions](/spec/#versions) says what a version promises, and the [changelog](/spec/changelog/) what each one changed.
