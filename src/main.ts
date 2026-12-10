import "./app.css";
import { explain, inTauri, loadCourse, openExample } from "./api";
import { h } from "./dom";
import { prepareCourse } from "./course";
import { smoke } from "./smoke";
import { createSession } from "./session";
import type { CourseDiagnostic } from "./types";

const app = document.querySelector<HTMLElement>(".app");
if (!app) throw new Error("index.html has no .app element.");

function report(items: CourseDiagnostic[], aside: boolean): HTMLElement {
  return h(
    "ul",
    { class: aside ? "report aside" : "report", "aria-label": "Course validation" },
    ...items.map((item) =>
      h(
        "li",
        {},
        h("span", { class: "kind" }, item.severity),
        item.message,
        item.path ? h("span", { class: "where" }, item.path) : null,
      ),
    ),
  );
}

async function start(root: HTMLElement) {
  if (!inTauri()) {
    root.append(h("p", { class: "quiet center" }, "This screen runs inside the Anneal window."));
    return;
  }
  try {
    // The pass over the folder comes first. Then the course is built, and a lesson or a
    // question that does not build is listed the same way. Either stops the session.
    let diagnostics = await openExample("intervals");
    if (!diagnostics.some((item) => item.severity === "error")) diagnostics = [...diagnostics, ...(await prepareCourse())];
    if (diagnostics.some((item) => item.severity === "error")) {
      root.append(h("main", { class: "work" }, h("h1", { class: "prompt" }, "Course validation"), report(diagnostics, false)));
      return;
    }
    const snapshot = await loadCourse();
    document.title = `${snapshot.title} · Anneal`;
    if (diagnostics.length) root.append(report(diagnostics, true));
    const session = createSession({
      retention: snapshot.retention,
      topics: snapshot.topics,
      // Re-read the course after each logged attempt so the schedule shown on a card is current.
      onlogged: async () => {
        const fresh = await loadCourse();
        session.update({ retention: fresh.retention, topics: fresh.topics });
      },
    });
    root.append(session.el);
    void smoke(root);
  } catch (reason) {
    root.prepend(h("p", { class: "banner", role: "alert" }, explain(reason)));
  }
}

void start(app);
