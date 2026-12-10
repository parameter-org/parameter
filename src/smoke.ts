// The app checking itself. Started with ANNEAL_SMOKE set, the app opens the example
// course, waits for the first lesson and the first question to be on screen, reports
// what it sees to the process, and exits. It is the one check that runs the real
// window: the build, the course scheme, and the session together.

import { explain, smokeEnabled, smokeReport } from "./api";

const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));

async function until<T>(read: () => T | null | undefined | false, label: string): Promise<T> {
  for (let tries = 0; tries < 200; tries += 1) {
    const found = read();
    if (found) return found;
    await wait(50);
  }
  throw new Error(`timed out waiting for ${label}`);
}

export async function smoke(root: HTMLElement): Promise<void> {
  if (!(await smokeEnabled())) return;
  const lines: string[] = [];
  try {
    const lesson = await until(() => root.querySelector<HTMLElement>(".slide:not([inert]) article.paper p"), "the first lesson");
    lines.push(`lesson: ${lesson.textContent?.slice(0, 60)}`);
    const shown = root.querySelectorAll(".error:not([hidden])");
    if (shown.length) throw new Error(`an error is on screen: ${shown[0].textContent}`);
    // Enter moves from the lesson to its first question.
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
    const prompt = await until(() => root.querySelector<HTMLElement>(".slide:not([inert]) div.prompt p"), "the first question");
    lines.push(`question: ${prompt.textContent?.slice(0, 60)}`);
    const field = await until(() => root.querySelector<HTMLInputElement>(".slide:not([inert]) input.field"), "the answer field");
    field.value = "not the answer";
    field.dispatchEvent(new Event("input", { bubbles: true }));
    field.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
    const verdict = await until(() => root.querySelector<HTMLElement>(".slide:not([inert]) .verdict"), "the verdict");
    lines.push(`verdict: ${verdict.textContent}`);
    await smokeReport(true, lines.join("\n"));
  } catch (reason) {
    lines.push(`failed: ${explain(reason)}`);
    await smokeReport(false, lines.join("\n"));
  }
}
