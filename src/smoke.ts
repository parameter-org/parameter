// The app checking itself. Started with ANNEAL_SMOKE set, the app opens the example
// course, goes through whatever the scheduler gives it first, reports what it saw to the
// process, and exits. It is the one check that runs the real window: the build, the
// course scheme, and the session together.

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

const current = (selector: string) => document.querySelector<HTMLElement>(`.card:not([inert]) ${selector}`);
const press = (key: string) => window.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true }));

export async function smoke(): Promise<void> {
  if (!(await smokeEnabled())) return;
  const lines: string[] = [];
  try {
    await until(() => current(".paper p, .prompt p"), "the first card");
    if (current("article.paper:not(.aside-lesson)") && !current("div.prompt")) {
      lines.push(`lesson: ${current(".paper p")?.textContent?.slice(0, 60)}`);
      // Enter moves from the lesson to its first question.
      press("Enter");
    }
    const prompt = await until(() => current("div.prompt p"), "the first question");
    lines.push(`question: ${prompt.textContent?.slice(0, 60)}`);
    const shown = document.querySelector(".card:not([inert]) .error");
    if (shown) throw new Error(`an error is on screen: ${shown.textContent}`);

    const field = current("input.field");
    const choice = current(".choices button");
    if (field instanceof HTMLInputElement) {
      // React reads the value through its own setter, so set it the way typing would.
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")?.set?.call(field, "not the answer");
      field.dispatchEvent(new Event("input", { bubbles: true }));
      await wait(50);
      field.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
      lines.push("answered: typed a wrong answer");
    } else if (choice) {
      choice.click();
      lines.push(`answered: picked ${choice.textContent}`);
    } else {
      throw new Error("the first question has no answer field and no choices");
    }
    const verdict = await until(() => current(".verdict"), "the verdict");
    lines.push(`verdict: ${verdict.textContent}`);
    const note = await until(() => current(".schedule"), "the schedule note");
    lines.push(`note: ${note.textContent}`);
    // Enter moves on to the next card.
    const before = document.querySelectorAll(".card").length;
    press("Enter");
    await until(() => document.querySelectorAll(".card").length > before, "the next card");
    lines.push(`cards after moving on: ${document.querySelectorAll(".card").length}`);
    await smokeReport(true, lines.join("\n"));
  } catch (reason) {
    lines.push(`failed: ${explain(reason)}`);
    await smokeReport(false, lines.join("\n"));
  }
}
