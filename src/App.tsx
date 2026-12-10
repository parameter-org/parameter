// The app: open the course, build it, list what is wrong with it, then study.

import { useCallback, useEffect, useState } from "react";
import { explain, inTauri, loadCourse, openExample } from "./api";
import { prepareCourse } from "./course";
import { Session } from "./Session";
import { smoke } from "./smoke";
import type { CourseDiagnostic, CourseSnapshot } from "./types";

function Report({ items, aside }: { items: CourseDiagnostic[]; aside: boolean }) {
  return (
    <ul className={aside ? "report aside" : "report"} aria-label="Course validation">
      {items.map((item, index) => (
        <li key={index}>
          <span className="kind">{item.severity}</span>
          {item.message}
          {item.path ? <span className="where">{item.path}</span> : null}
        </li>
      ))}
    </ul>
  );
}

export function App() {
  const [diagnostics, setDiagnostics] = useState<CourseDiagnostic[]>([]);
  const [snapshot, setSnapshot] = useState<CourseSnapshot | null>(null);
  const [failed, setFailed] = useState<string | null>(null);

  useEffect(() => {
    if (!inTauri()) return;
    (async () => {
      // The pass over the folder comes first. Then the course is built, and a lesson or a
      // question that does not build is listed the same way. Either stops the session.
      let found = await openExample("intervals");
      if (!found.some((item) => item.severity === "error")) found = [...found, ...(await prepareCourse())];
      setDiagnostics(found);
      if (found.some((item) => item.severity === "error")) return;
      const course = await loadCourse();
      document.title = `${course.title} · Anneal`;
      setSnapshot(course);
      void smoke();
    })().catch((reason) => setFailed(explain(reason)));
  }, []);

  // Re-read the course after each logged attempt, so the schedule shown on a card is current.
  const refresh = useCallback(async () => setSnapshot(await loadCourse()), []);

  if (!inTauri()) return <p className="quiet center">This screen runs inside the Anneal window.</p>;
  if (failed) {
    return (
      <p className="banner" role="alert">
        {failed}
      </p>
    );
  }
  if (!snapshot) {
    if (!diagnostics.length) return null;
    return (
      <main className="work">
        <h1 className="prompt">Course validation</h1>
        <Report items={diagnostics} aside={false} />
      </main>
    );
  }
  return (
    <>
      {diagnostics.length ? <Report items={diagnostics} aside /> : null}
      <Session retention={snapshot.retention} topics={snapshot.topics} onLogged={refresh} />
    </>
  );
}
