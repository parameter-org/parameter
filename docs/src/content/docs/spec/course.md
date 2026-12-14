---
title: Course
description: The specification of a course - its folder, its manifest, its topics and questions, the one edge between topics, what a question observes about an answer, and what is an error.
---

This is the specification of a Parameter course, in Parameter 0.1. A course that follows it can be read by any tool for Parameter 0.1, and graded the same way by any player. The guides, [Your first course](/course/first-course/) and the pages beside it, teach the same things by example. Where they differ, this page is right.

What a course's components can import from a player is in the [player specification](/spec/player/#the-parameter-module). What a learner does, each answer and each lesson they read, is kept in the [log](/spec/log/). The [conformance suite](/spec/#conformance) checks an implementation against all three.

## 1. A course

A course is a folder that holds `parameter.toml` and a folder named `src`, and usually `parameter.lock`. Every path in a course is relative to the course folder and uses `/`.

```
parameter.toml          the manifest
parameter.lock          the history of its topics' names (section 9)
src/                    the course itself
  01-foundations/       a group
    02-equality/        a topic
      topic.mdx
      01-what-stays/    a question
        question.mdx
```

A course is only its files as written. A tool that reads a course writes nothing into `src/`.

### The source

A course is identified by its **source**, which its manifest names, as a Go module is by its path: the address the course is fetched from, without a scheme. A course at the root of the repository `https://github.com/someone/music` is `github.com/someone/music`, and one in its folder `intervals` is `github.com/someone/music/intervals`. The source stays the same wherever the files are: in a checkout, a copy, or an archive, so a learner's answers follow the course and not the folder.

A fork that fixes or improves a course keeps its source, and a learner's answers carry over to it. A copy that becomes a different course names its own source, and its learners start over. A course that is rewritten keeps its source, and records in its [history](#9-history-parameterlock) the topics it removed: learners start over on those, and keep the rest.

A checker may warn when a course in a Git repository names a source other than the one the repository's remote gives: the remote's address without its scheme, user, or `.git`, then `/` and the course's folder in the repository. That is usually a copied course whose source was never changed.

A version of a course is a Git tag in its repository, and not part of its source.

## 2. The manifest

`parameter.toml` is TOML with the keys below, at the top level.

```toml
source = "github.com/someone/equations"
title = "Linear equations"
parameter = "0.1"
```

| Key | Required | Value |
| --- | --- | --- |
| `source` | yes | The address the course is fetched from, which identifies it, as [above](#the-source): a string that is not blank, with no spaces, no scheme (`://`), and no `/` at either end. |
| `title` | yes | A string that is not blank. |
| `parameter` | yes | The version of Parameter the course is written for, as a string of a major and a minor version: `"0.1"`. It is the oldest version that reads the course. A tool reads a course for its own major version and its own minor version or an older one, and refuses any other, saying which version it is. |
| `description` | no | A string. |

An unknown key is an error, and so is a value of the wrong type.

## 3. Topics and questions

Every folder in `src/` is one of three things:

| A folder that holds | Is |
| --- | --- |
| `topic.mdx` | a **topic** |
| `question.mdx`, and is below a topic | a **question** of that topic |
| neither | a **group**, which only contributes its name to the names below it |

A folder whose name starts with `_` is a **draft**: no topic or question is looked for in it. Its files can still be linked to. A file or folder whose name starts with `.` is never read. Every other file and folder is the course's to arrange, and is read only when something links to it (section 7).

These are errors:

- a topic inside another topic
- a question or a topic inside a question
- a `question.mdx` that is not below a topic, or that is in the same folder as a `topic.mdx`
- a `topic.mdx` or a `question.mdx` directly in `src/`
- a missing `src/`, or a `src/` with no topic
- a topic with no question

### Names

A **name part** is one or more lowercase ASCII letters, digits, and `-`, not starting or ending with `-`.

A folder may start with an **order number**: digits and a `-`. It is not part of the folder's name, so `02-equality` is named `equality`.

- A **topic's name** is the names of the folders from `src/` down to the topic, joined with `/`: `foundations/equality`.
- A **question's name** is its topic's name, `/`, and the names of the folders from the topic down to the question: `foundations/equality/harder/two-moves`.

A folder that holds a topic or a question, or is on the way to one, must have a name that is a name part, or it is an error. Any other folder may be named anything. Two topics with one name, or two questions of one topic with one name, are an error.

A name is a path, so renaming or moving a topic's folder changes its name. Section 9 says how a course records that, so a learner's progress follows the topic.

### Order

Folders sort the way a file browser sorts them: runs of digits compare as numbers, and the rest as text, so `2` comes before `10` and `9-scales` before `10-chords`. Topics are in the order of their paths, folder by folder, and so are a topic's questions. Order numbers are only a way to choose that order.

## 4. The two files

`topic.mdx` and `question.mdx` are each a **header** and a **body**. When the first line of the file is `+++`, the header is the TOML between it and the next line that is `+++`, and the body is everything after. Otherwise the header is empty and the whole file is the body. A header that is opened and never closed is an error.

The body is MDX, in the dialect below. Section 7 says what it may link to.

### The body

A body is **MDX 3**: Markdown, with JSX, JavaScript expressions in braces, and `import` and `export` statements. On top of CommonMark, its Markdown has **GitHub's extensions** and a few more, and no others: tables, struck-through text (`~~gone~~`), task lists, footnotes, a bare `https://` or `www.` address as a link, and alerts, from GitHub; and definition lists, subscript and superscript, and TeX maths between dollar signs ([below](#maths)).

- **The header is not part of the body.** From the first `+++` line through the closing one is front matter, which the compiler steps over, so a line number in an error is a line of the whole file.
- **Tags are JSX, not HTML.** A lowercase tag is an HTML element and has to be closed. Attributes are JSX, so a class is `className`. An HTML comment, `<!-- … -->`, is an error: a comment is `{/* … */}`.
- **A capitalised tag is a component.** It has to be imported (section 7) or defined in the body with a named export, `export function Tap() { … }`. One that is neither is an error. `export default` is not a component: in MDX it wraps the whole body as a layout.
- **The JSX is compiled for React's automatic runtime,** so a compiled body imports `react/jsx-runtime`, which a player provides ([the player specification](/spec/player/)).

A body, compiled, is a component. **Rendered with nothing answered, and with no components given to it, it is the HTML that MDX 3 and GitHub's Markdown make of it:** `**strong**` is `<strong>`, a table is a `<table>` with a `style` for each column's alignment, a task is a disabled checkbox, a footnote is a numbered link to a section at the end, and an alert is GitHub's markup for it. The extensions beyond GitHub's are these:

| Written | Is |
| --- | --- |
| `> [!TIP]` on a quote's first line, alone, and the quote after it; likewise `[!NOTE]`, `[!IMPORTANT]`, `[!WARNING]`, and `[!CAUTION]`, in any case | An **alert**, as on GitHub: `<div class="markdown-alert markdown-alert-tip">`, whose first child is `<p class="markdown-alert-title">Tip</p>` and the rest the quote's content. A quote with anything else on its first line is a quote. |
| `Term`, then `: Its definition` on the next line | A **definition list**: `<dl>`, `<dt>`, and `<dd>`. A term may have several definitions. |
| `H~2~O`, `x^2^` | **Subscript** and **superscript**: `<sub>` and `<sup>`. The text between has no spaces, so `~5 minutes, or ~10` is plain text. Two tildes are still struck through. |
| `$\pi r^2$`, `$$` around a block | **Maths** ([below](#maths)). |

The dialect is defined by those two specifications, MDX 3's and GitHub's, by the table above, and by the rules on this page. The [compile cases](/spec/#conformance) show what a body may and may not hold. Parameter's own builder compiles bodies with [Sätteri](https://github.com/bruits/satteri)'s MDX compiler, and a player may use any compiler that reads the dialect. **A Markdown image of a course file is an import of that file.** `![A scale](scale.svg)` is the same as importing `./scale.svg` and giving it to the image as `src`, so its path follows the import rules (section 7), and a player gives it an address as it does any media file. An image on the web keeps its address.

### Maths

Maths is **TeX between dollar signs**, as on GitHub: `$\pi r^2$` within a line, and `$$` on lines of their own around a block.

```mdx
The area of a circle is $\pi r^2$.

$$
x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}
$$
```

- **It is shown as MathML,** the browser's own maths, with the TeX kept in an `<annotation encoding="application/x-tex">` for a screen reader and for copying. Inline maths is a `<span class="math math-inline">`, and a block a `<div class="math math-display">`, each holding one `<math>`.
- **The TeX is the maths of LaTeX and KaTeX:** fractions, roots, sums and integrals, Greek letters, accents, `\text`, `\mathbb` and the other alphabets, matrices and the `aligned`, `cases`, and `array` environments, and `\newcommand` within one piece of maths. Parameter's builder converts it with [math-core](https://github.com/tmke8/math-core), whose list of commands is the list a course may use.
- **TeX that cannot be read is an error,** such as an unknown command or a missing argument, and the checker quotes it.
- **A dollar sign that is not maths is written `\$`.** Inline maths has no space just inside its dollars, so `$5 and $10` is an error, not the maths `5 and `: it would almost always be two prices.

### Topic header

```toml
title = "One-step equations"
requires = ["foundations/equality", "foundations/integers"]
```

| Key | Value |
| --- | --- |
| `title` | A string. When it is missing or blank, the title is the topic's name. |
| `requires` | A list of topic names. No name twice. Section 5. |

Both keys are optional. An unknown key is an error. The body is the topic's **lesson**. An empty lesson is a warning.

### Question header

```toml
pass = 0.6
```

The header is optional. It holds only `pass`, the [pass mark](#6-results-and-grading) of a question answered by a component of the course's own: a number above 0 and at most 1. When it is missing it is 1, full marks. A question answered with `<Choice>` or `<Input>` passes only with full marks, since either is right or wrong, so a `pass` in its header is an error. Any other value, or any other key, is an error. The answer is not in the header: a header with `kind`, `accept`, `choices`, `answer`, or `criterion` is an error that says to write it in the body.

The body is the question's **prompt**, and is required. It says how the question is answered, as the next section does.

### Answering a question

A question is answered with one of the two **question elements** of the [`parameter` module](/spec/player/#the-parameter-module), which its own file imports and writes in its body, or with a component of the course's own:

| Written | The learner |
| --- | --- |
| `<Choice>`, holding `<Option>`s | picks one of the options |
| `<Input answer="…" />` | types an answer |
| neither | uses the course's component, which [answers the question](/spec/player/#usequestion) |

```mdx
import { Choice, Option } from "parameter"

Which is a perfect fifth above C?

<Choice>
  <Option>F</Option>
  <Option correct>G</Option>
  <Option>B</Option>
</Choice>
```

```mdx
import { Input } from "parameter"

Water boils at <Input answer={["100", "100 °C"]} /> at sea level.
```

They are imported like any component, by name or under another name: `import { Input as Blank } from "parameter"` makes `<Blank>` the element. A `<Choice>` that is not imported from `parameter` is not the element: it is a component of the course's own, or, if it is neither imported nor defined, an error. Only a question's own file imports them. A lesson, a snippet, or a component that imports `Choice`, `Option`, or `Input` from `parameter` is an error. A component that answers a question calls [`useQuestion()`](/spec/player/#usequestion) instead. Their attributes are written out as literals, so a tool reads the answer from the file without running it.

**`<Choice>`** holds only `<Option>`s: two or more, and no two with the same text. Exactly one is marked `correct`, written alone: `<Option correct>`. An option holds what a body holds: Markdown, such as `**x** = 4`, an image of the course, several paragraphs, and components.

```mdx
<Choice>
  <Option correct>
    ![A balance with both pans level](level.svg)

    Both pans hold the same.
  </Option>
  <Option>![A balance tipped to the left](tipped.svg)</Option>
</Choice>
```

An option's **text** is what it says as plain text: its words, each image by its description, and a space between blocks, such as two paragraphs, with every run of whitespace made one space. `**x** = 4` is `x = 4`. An option with no text, such as one that is only a component, is named by its place, from 1: `option 2`. Two options with the same text, other than none, are an error. `<Choice>` takes no attributes, and `<Option>` takes only `correct`. A player shows the options in the order they are written.

**`<Input>`** closes itself, and takes one attribute, `answer`: a string, `answer="6"`, or a list of strings in braces, `answer={["6", "six"]}`, each one a way to write the answer. It has at least one that is not blank. An answer listed twice is a warning. It can stand in a sentence or on its own line, and the player draws a field there.

Either element can stand anywhere in the body, inside other Markdown or inside a component of the course's: an `<Input>` in a sentence, a list, or a table cell, and a `<Choice>` in a layout component. A question has at most one `<Choice>` or `<Input>`. With neither, it is answered by a component of its own, so its prompt must import or define a component, or it is an error. An `<Option>` outside a `<Choice>` is an error.

## 5. Requires

`requires` is the one edge between topics. It says this topic builds on those: a learner needs them first. A player does not teach a topic before every topic it requires.

A name in `requires` must be a topic of the course, and not the topic itself, or it is an error. The `requires` edges may not form a cycle.

What else a player does with the graph, such as reviewing a topic less because later topics build on it, is the tool's own.

## 6. Results and grading

Every answer to a question ends in a **result**: what the question observed, and nothing about what it means for memory. What a player does with a result is its own.

| Field | Is |
| --- | --- |
| `score` | A number from 0 to 1: how much of the answer was right. A check that can only tell right from wrong gives 0 or 1. |
| `response` | Optional. What the learner gave, as text: the typed answer, the option, or what a component says they did, for the log. |

An answer **passed** when its score reached the question's pass mark, `pass`. The author decides how good is good enough, in the question's header, and a tool works out whether an answer passed from the two.

Anything else about an answer is the player's to record, not the question's: how long it took, which a question cannot see, or how hard it felt, which a player can ask the learner. [The log](/spec/log/#an-answer) has a place for both.

Each way to answer gives its score this way:

| Answered with | The learner gives | `score` | `response` |
| --- | --- | --- | --- |
| `<Choice>` | one of the options, by its place among them, from 0 | 1 for the option marked `correct`, 0 for any other | the option's text |
| `<Input>` | non-empty text | 1 when it [matches](#61-matching) any of `answer`, 0 otherwise | the text |
| a component | whatever the component asks | what the component answers with, through [the player specification](/spec/player/#the-parameter-module) | what the component reports |

A score sent with a choice or a typed answer is ignored: the check works it out. A score outside 0 to 1 is not a result, and is refused. A `<Choice>` or an `<Input>` scores 0 or 1, and passes only with 1: `pass` is for a component that gives partial credit.

A player may show the right option, or the first of `answer`, without the learner answering. That is not an answer and has no result.

### 6.1 Matching

A given string matches an expected one when they are equal after each is put in Unicode's composed form (NFC), trimmed, has every run of whitespace made one space, and is case-folded by Unicode's default case folding, then put in composed form again. So `é` typed as one character matches `é` typed as `e` and an accent, `É` matches `é`, and `STRASSE` matches `straße`. An empty given string matches nothing.

Nothing else is done: `x=4` does not match `x = 4`, `4` does not match `x = 4`, and `0.5` does not match `1/2`. An author lists each form an answer may take in `answer`, and a check that needs more, such as comparing numbers, is a component of the course's own.

## 7. Links

A body or a component links to other files of the course. A link is written in one of three forms:

| Form | Leads to |
| --- | --- |
| `./name`, `../name`, or a bare relative path in a Markdown image | the path relative to the folder of the file it is written in |
| `@/name` | the path relative to `src/` |
| `parameter`, `react`, `react/jsx-runtime` | the modules a player provides ([the player specification](/spec/player/#what-a-player-provides)) |

A link that leaves the course folder, or enters a folder whose name starts with `.`, is an error. An import of anything else, such as a package name, is an error.

A path leads to the file at that path, so a link names the file with its extension: `./Balance.tsx`, not `./Balance`. A link to a file that does not exist is an error.

### What can be linked

| File | Linked by | Gives |
| --- | --- | --- |
| A component: `.tsx`, `.ts`, `.jsx`, `.js` | `import` or `import("…")` with a plain string | Its exports. A component's own imports follow the same rules. |
| A snippet: any `.mdx` file that is not a topic's or a question's | `import`, with the extension written | A component that shows it. |
| An image | a Markdown image, `![description](path)`, or `import` | In an image, the picture. Imported, its address. A Markdown image with no description is a warning. |
| A sound or a video | `import` | Its address. |
| A stylesheet: `.css` | `import "./file.css"` | Its rules, put on the page once. It is CSS, or it is an error. It may not `@import`, or use `url()` to name a course file; a comment or a string that mentions either names nothing. |
| Data: `.json` | `import`, plain or `with { type: "json" }` | Its value. |

An import may carry attributes only when it is of a `.json` file, and only `with { type: "json" }`, as standard JavaScript writes it; any other attribute is an error, and so is an `import()` given options. A stylesheet is imported for its rules, with no attribute.

Media is any file whose type is `image/*`, `audio/*`, or `video/*`. A sound or a video in a Markdown image is an error. A `src="…"` attribute with a plain path in a body is an error: a file a body uses is imported, or shown as a Markdown image.

A Markdown link in a body leads to the web: an address that starts with `http://`, `https://`, `mailto:`, or `tel:`, or a place on the same page, `#name`. A link to anything else is an error. A body never sends a learner to another lesson, because what is shown next is the player's to decide.

## 8. Errors and warnings

A course with an **error** is not a course: a tool refuses to load it. A **warning** is something the author probably did not mean, and the course still loads.

The errors and warnings are every "is an error" and "is a warning" on this page, and this one, which only building the course can find:

- a body or a component that does not compile

A component that throws when it is shown is a mistake in the course's code, as it would be in any program. A player shows an error in its place and goes on; it is not an error in the course's form, and no checker can find every one.

A checker reports each problem with the file it is in. It does not stop at the first.

## 9. History: `parameter.lock`

`parameter.lock` records what became of each topic name that has left the course, so a tool can join a learner's old answers to the topics they are about now. It is written by a tool, `parameter lock`, and not by hand, and it is kept with the course. A course without one is valid, and a topic that moves in it starts learners over.

```toml
[[moved]]
from = "frame"
to = ["intervals/frame"]

[[moved]]
from = "equality"
to = ["balance", "both-sides"]

[topics]
"balance" = ["weigh-it"]
"both-sides" = ["add-to-both", "subtract-from-both"]
"intervals/frame" = ["frame-on-d", "the-middle-note"]
```

It is TOML with two keys, and anything else in it is an error.

| Key | Value |
| --- | --- |
| `moved` | A list of records, oldest first. Each has `from`, a topic name that left the course, and `to`, the list of names it became. |
| `topics` | Every topic when the file was last written, each with the list of its questions' names under it. A tool uses it to tell what has changed since. |

One kind of record says everything that can happen to a topic:

| `to` holds | The topic was |
| --- | --- |
| one name | renamed or moved |
| several names | split into those topics |
| no names | removed |

Two records that lead to the same name are a merge.

### Following a name

A tool finds the topics a name stands for now this way:

1. A name that is a topic of the course is that topic, whatever the history says. A name used again means the topic that has it now.
2. Otherwise, every record whose `from` is the name leads to each name in its `to`, and each of those is followed in the same way, until it reaches topics of the course. A name already followed is not followed again.

A name may lead to several topics, after a split, or to none, after a removal or when the history does not know it.

### What is an error

A name in a record that is not a usable topic name, a `to` that names something that is not a topic of the course, not the `from` of a record, and not in `topics`, and a record whose `to` holds its own `from`, are errors. A course whose topics differ from the ones `topics` records is a warning: the lock file is out of date. A player opens such a course. A tool for authors may refuse it, so that every move is recorded before a course is published.

## Versions

Every specification here is part of one version of Parameter, written in the course's `parameter.toml`. [Versions](/spec/#versions) says what a version promises, and the [changelog](/spec/changelog/) what each one changed.
