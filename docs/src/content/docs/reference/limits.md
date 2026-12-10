---
title: Limits and what is next
description: What Anneal does not do, in one list, with what each would take.
---

Everything on this page is not built. Other pages link here instead of saying "not yet" themselves.

## Courses

| Not built | What there is now | What it would take |
| --- | --- | --- |
| **Asking before a course is opened** | A course's components run with the app's privileges, with no sandbox. The app opens any folder the person chooses without a question. | A prompt the first time a folder is opened, and a content security policy for the page. |
| **Opening a course from a link** | A course is a folder on disk. Someone who wants a course from a repository clones it. | Fetching the repository, and the prompt above. |
| **Packages** | A course imports its own files, `anneal`, and `react`. A course that needs a library carries the code. | An install step, which the format avoids on purpose. |
| **Tables and the rest of GitHub's Markdown** | A body is plain Markdown: headings, lists, emphasis, code, links, images. A table, struck-through text, a task list, and a bare address are shown as the text they were typed as. | The `remark-gfm` plugin, which most site builders turn on by default. |
| **Links in a lesson** | A Markdown link is put on the page as written. Nothing opens an outside link in the browser, and a link to another lesson leads nowhere. Neither is checked. | Opening an outside link in the browser, and an error for a link to a file. |
| **Importing a stylesheet or a data file** | A course imports components, `.mdx` files, and media. `import "./x.css"` and `import data from "./x.json"` fail the build. A component styles itself with the `style` prop and keeps its data in a `.ts` file. | Two more kinds of file in the builder. |
| **A promise about how a component looks** | A component is on the app's page, so the app's fonts and colours apply to it, and the examples use two of the app's class names, `choices` and `primary`. None of that is written down as something a course can rely on. | Naming the CSS variables and classes a course may use, and keeping them. |
| **One command an author can install** | The two checks are run from this repository, one with `cargo` and one with `npm`. | A package that carries the checks and the `anneal` types. |
| **Maths and code highlighting** | A lesson shows them as plain text, or with a component the course brings. | Plugins for the MDX compiler, which takes them. |
| **Settings for a group** | A group is a folder and nothing more. It has no title of its own. | A file such as `group.toml`. |
| **Composing two courses** | Topic names are local to one folder. A course's `id` is used for one thing: where the learner's progress is kept. Nothing lets one course require a topic of another. | Topic names that include the course, and a rule for which version of the other course is meant. |

## Scheduling

| Not built | What there is now | What it would take |
| --- | --- | --- |
| **Fitting FSRS to the learner** | FSRS's default parameters, an average over many people. A stress test shows a learner who differs from them is [reviewed late](/reference/scheduling/#what-the-scheduler-cannot-see). | Running the FSRS optimizer over the attempt log, which is already in the form it reads, and keeping the result beside the log. |
| **A probe that does not write an attempt** | Every line in the log updates a memory. A locked topic is never shown, so a `requires` edge that is not needed cannot be found from the log. | A rated record that is kept apart from the log, so an edge can be tested without teaching the topic. |
| **A cap on new topics in a session** | A due review that covers more than one topic comes before a new topic, and that is the only brake. | A limit the person sets, next to the retention target. |

## The app

| Not built | What there is now | What it would take |
| --- | --- | --- |
| **Live preview while writing** | The author opens the course again from **Courses** to see a change. | Watching the folder and rebuilding the files that changed. |
| **Keeping a build between runs** | The course is built each time it is opened. This is fast for the sizes that exist: see [How long things take](/reference/app/#how-long-things-take). | A cache on disk keyed by the contents of each file. It matters only for a course with thousands of files. |
| **A packaged release** | The app is run from this repository with `npm run tauri dev`. A release build has not been tested. | Building and signing it, and checking that the bundled example courses open. |
