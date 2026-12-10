// The study reel: one card per viewport, placed with a transform. A lesson card, then a
// question card, then its verdict; the scheduler's next piece is fetched while the verdict
// is up and placed below it. The reel itself is plain DOM: state lives in the slide
// records, and a card is repainted when its own phase changes. A lesson and a prompt are
// MDX from the course, and each is a React tree mounted into its card.

import { explain, loadStep, submitAttempt } from "./api";
import { cx, h } from "./dom";
import { daysUntilDue, dueIn } from "./format";
import { choiceForKey, feedMove, isContinueKey, isLessonKey, modifierLabel, rateForKey } from "./keys";
import { mountContent, type Mounted } from "./content";
import type { Outcome, Step, TopicCard } from "./types";

export interface SessionOptions {
  retention: number;
  topics: TopicCard[];
  /** Called after each logged attempt. The host re-reads the course and calls `update`. */
  onlogged: () => Promise<void>;
}

export interface Session {
  el: HTMLElement;
  update(view: { retention: number; topics: TopicCard[] }): void;
  destroy(): void;
}

type AskPhase = "ask" | "rate" | "revealed" | "result";

interface Card {
  id: string;
  el: HTMLElement;
  work: HTMLElement;
  // The prompt or lesson, mounted once. Its component keeps its own state, so this node
  // stays put while the rest of the card is repainted around it. Undefined until built.
  doc?: HTMLElement | null;
  content?: Mounted;
}

interface AskSlide extends Card {
  kind: "ask";
  step: Step;
  phase: AskPhase;
  text: string;
  picked: string | null;
  outcome: Outcome | null;
  // The next card has been fetched and placed below this verdict.
  opened: boolean;
  // The course was re-read after this attempt, so the schedule on the card is current.
  settled: boolean;
}

interface LessonSlide extends Card {
  kind: "lesson";
  step: Step;
  // The question card this lesson was opened from, when it was opened rather than taught.
  from: string | null;
}

interface EmptySlide extends Card {
  kind: "empty";
}

type Slide = AskSlide | LessonSlide | EmptySlide;

const PASSES = 3;

export function createSession(options: SessionOptions): Session {
  const { onlogged } = options;
  let retention = options.retention;
  let topics = options.topics;
  const mod = modifierLabel();

  const slides: Slide[] = [];
  let at = 0;
  let busy = false;
  let error: string | null = null;
  // Fetched while the verdict is up, so moving on does not wait on the round trip.
  let upcoming: Promise<Step | null> | null = null;
  let serial = 0;
  let alive = true;

  const reel = h("div", { class: "reel", "aria-label": "Study" });
  // The error shown when there is no card to show it on.
  const lone = h("p", { class: "error center", role: "alert", hidden: true });
  const study = h("div", { class: "study" }, reel, lone);

  // ---- cards ------------------------------------------------------------------------------

  function uid(prefix: string): string {
    serial += 1;
    return `${prefix}-${serial}`;
  }

  function card(prefix: string): Card {
    const work = h("div", { class: "work" });
    return { id: uid(prefix), el: h("section", { class: "slide" }, work), work };
  }

  function lessonSlide(step: Step, from: string | null = null): LessonSlide {
    return { ...card("lesson"), kind: "lesson", step, from };
  }

  function askSlide(step: Step): AskSlide {
    return {
      ...card("ask"),
      kind: "ask",
      step,
      phase: "ask",
      text: "",
      picked: null,
      outcome: null,
      opened: false,
      settled: false,
    };
  }

  // The card below a verdict is the scheduler's next piece, not a prebuilt course list.
  function cardsFor(next: Step | null): Slide[] {
    if (!next) return [{ ...card("empty"), kind: "empty" }];
    const ask = askSlide(next);
    if (next.showLesson && next.lesson) return [lessonSlide(next), ask];
    return [ask];
  }

  function focusedAsk(): AskSlide | null {
    const slide = slides[at];
    if (!slide || slide.kind !== "ask" || slide.phase === "result") return null;
    return slide;
  }

  // ---- placing ----------------------------------------------------------------------------

  // Cards are placed with a transform, not by scrolling the reel: WebKit cancels a programmatic
  // smooth scroll as soon as trackpad wheel events arrive, and a mandatory snap then pulls the
  // reel back to the old card. A transition cannot be interrupted that way.
  function place() {
    slides.forEach((slide, i) => {
      const offset = i - at;
      slide.el.dataset.i = String(i);
      slide.el.style.setProperty("--offset", String(offset));
      slide.el.toggleAttribute("inert", offset !== 0);
      slide.el.classList.toggle("far", Math.abs(offset) > 1);
      slide.work.classList.toggle("beat", offset === 0);
    });
  }

  // Insert cards at an index. They are painted at their resting offset before anything
  // moves, so a card that then becomes current slides in instead of appearing.
  function insert(index: number, ...items: Slide[]) {
    const before = slides[index] ?? null;
    slides.splice(index, 0, ...items);
    for (const slide of items) {
      paint(slide);
      if (before) before.el.before(slide.el);
      else reel.append(slide.el);
    }
    place();
    void reel.offsetWidth;
  }

  function go(index: number) {
    if (index === at || index < 0 || index >= slides.length) return;
    const leap = Math.abs(index - at) > 1;
    at = index;
    // A jump of more than one card lands without a transition: the frame is computed with
    // transitions off, then they are switched back on with nothing left to animate.
    if (leap) reel.classList.add("leap");
    place();
    if (leap) {
      void reel.offsetWidth;
      reel.classList.remove("leap");
    }
    syncError();
    focusField();
  }

  function canMove(dir: -1 | 1): boolean {
    if (dir < 0) return at > 0;
    if (at < slides.length - 1) return true;
    const slide = slides[at];
    return !!slide && slide.kind === "ask" && slide.phase === "result" && !slide.opened;
  }

  function backward() {
    if (at > 0) go(at - 1);
  }

  // Jump to the lesson for the current question, or back to the question from its lesson.
  function openLesson(): boolean {
    const slide = slides[at];
    if (!slide) return false;
    if (slide.kind === "lesson") {
      if (slide.from == null) return false;
      const target = slides.findIndex((item) => item.id === slide.from);
      if (target < 0) return false;
      go(target);
      return true;
    }
    if (slide.kind !== "ask" || !slide.step.lesson) return false;
    for (let index = at - 1; index >= 0; index -= 1) {
      const above = slides[index];
      if (above.kind === "lesson" && above.step.topic === slide.step.topic) {
        above.from = slide.id;
        paint(above);
        go(index);
        return true;
      }
    }
    insert(at, lessonSlide(slide.step, slide.id));
    syncError();
    return true;
  }

  async function continueFromLesson(slide: LessonSlide) {
    if (slide.from != null) {
      const target = slides.findIndex((item) => item.id === slide.from);
      if (target >= 0) {
        go(target);
        return;
      }
    }
    await forward();
  }

  // Put the caret in the answer field whenever a typed question is current.
  function focusField() {
    const slide = slides[at];
    if (!slide || slide.kind !== "ask") return;
    if (slide.phase !== "ask" && slide.phase !== "revealed") return;
    const kind = slide.step.check.kind;
    if (kind !== "exact" && kind !== "self") return;
    const field = slide.work.querySelector<HTMLInputElement | HTMLTextAreaElement>(".field");
    if (!field || field.disabled || document.activeElement === field) return;
    field.focus({ preventScroll: true });
    const end = field.value.length;
    field.setSelectionRange(end, end);
  }

  // ---- state that is synced in place, not repainted ----------------------------------------

  function setBusy(flag: boolean) {
    busy = flag;
    syncBusy();
  }

  function syncBusy() {
    for (const button of reel.querySelectorAll<HTMLButtonElement>("button[data-live]")) button.disabled = busy;
  }

  function showError(message: string | null) {
    error = message;
    syncError();
  }

  // The error sits on the current card. With no card at all it sits in the study by itself.
  function syncError() {
    const current = slides[at] ?? null;
    for (const slide of slides) {
      const slot = slide.work.querySelector<HTMLElement>(":scope > .error");
      if (!slot) continue;
      const show = slide === current && error != null;
      slot.textContent = show ? error : "";
      slot.hidden = !show;
    }
    const alone = !current && error != null;
    lone.textContent = alone ? error : "";
    lone.hidden = !alone;
  }

  function syncPicked(slide: AskSlide) {
    for (const button of slide.work.querySelectorAll<HTMLElement>(".choices button[data-option]")) {
      button.classList.toggle("picked", button.dataset.option === slide.picked);
    }
  }

  // What the attempt did to the schedule, in one quiet line above the Next button.
  function syncSchedule(slide: AskSlide) {
    if (slide.phase !== "result") return;
    const text = [scheduleNote(slide), refreshedNote(slide)].filter(Boolean).join(" ");
    let node = slide.work.querySelector<HTMLElement>(":scope > .schedule");
    if (!text) {
      node?.remove();
      return;
    }
    if (!node) {
      node = h("p", { class: "quiet schedule" });
      slide.work.querySelector(":scope > .actions")?.before(node);
    }
    node.textContent = text;
  }

  // ---- painting ---------------------------------------------------------------------------

  // Rebuild everything on the card except its document node.
  function paint(slide: Slide) {
    if (slide.doc === undefined) slide.doc = buildDoc(slide);
    const { work, doc } = slide;
    for (const node of Array.from(work.childNodes)) if (node !== doc) node.remove();
    const head = buildHead(slide);
    const body = buildBody(slide);
    if (doc) {
      if (doc.parentNode !== work) work.append(doc);
      doc.before(...head);
      doc.after(...body);
    } else {
      work.append(...head, ...body);
    }
    const area = work.querySelector<HTMLTextAreaElement>("textarea.field");
    if (area) fit(area);
    if (slide.kind === "ask") syncSchedule(slide);
    syncBusy();
    syncError();
  }

  function buildDoc(slide: Slide): HTMLElement | null {
    if (slide.kind === "empty") return null;
    const { step } = slide;
    if (slide.kind === "lesson") {
      const el = h("article", { class: "paper" });
      slide.content = mountContent(el, { path: step.lessonPath });
      return el;
    }
    const el = h("div", { class: "prompt" });
    // A custom check is a component in the prompt. It reports the score, and the report
    // counts only while this card is the question being asked.
    const onSubmit =
      step.check.kind === "custom"
        ? (score: number) => {
            if (focusedAsk() === slide) void send({ score });
          }
        : undefined;
    slide.content = mountContent(el, { path: step.promptPath, onSubmit });
    return el;
  }

  function buildHead(slide: Slide): HTMLElement[] {
    if (slide.kind === "empty") {
      const learned = topics.filter((item) => item.recall != null).length;
      const waits = topics
        .map((item) => daysUntilDue(item, retention))
        .filter((value): value is number => value != null && value > 0);
      const head: HTMLElement[] = [
        h("p", { class: "eyebrow" }, h("span", { class: "status" }, "All caught up")),
        h("h1", { class: "prompt" }, "Nothing is due."),
      ];
      if (topics.length) {
        head.push(
          h("p", { class: "quiet" }, `${learned} of ${topics.length} learned.`, waits.length ? ` Next review ${dueIn(Math.min(...waits))}.` : null),
        );
      }
      return head;
    }
    if (slide.kind === "lesson") {
      return [
        h(
          "div",
          { class: "eyebrow" },
          h("span", { class: "where" }, h("span", { class: "status" }, "Lesson")),
          slide.from != null
            ? h(
                "button",
                { type: "button", class: "text", "aria-keyshortcuts": "Meta+L Control+L", onclick: () => openLesson() },
                "Back to question ",
                key(`${mod}L`),
              )
            : null,
        ),
        h("h1", { class: "prompt" }, slide.step.title),
      ];
    }
    return [eyebrow(slide)];
  }

  function buildBody(slide: Slide): HTMLElement[] {
    if (slide.kind === "empty") return [errorSlot()];
    if (slide.kind === "lesson") {
      const label = slide.from != null ? "Back to question" : "Next";
      return [nextButton(label, () => void continueFromLesson(slide)), errorSlot()];
    }
    return slide.phase === "result" ? resultBody(slide) : askBody(slide);
  }

  function resultBody(slide: AskSlide): HTMLElement[] {
    const mark = slide.outcome ? verdict(slide.outcome) : null;
    const answer = answerLine(slide);
    const check = slide.step.check;
    const parts: (HTMLElement | null)[] = [];

    if (check.kind === "choice") {
      parts.push(
        h(
          "div",
          { class: "choices settled", role: "group", "aria-label": "Choices" },
          ...check.choices.map((option) => {
            const right = answer != null && same(option, answer);
            const picked = slide.picked != null && same(option, slide.picked);
            return h(
              "button",
              { type: "button", class: cx(picked && "picked", right && "right", picked && !right && "wrong"), disabled: true },
              h("span", { class: "mark", "aria-hidden": "true" }, right ? "✓" : picked ? "✗" : ""),
              h("span", {}, option),
              picked ? h("span", { class: "label" }, "your pick") : null,
            );
          }),
        ),
      );
    } else if (slide.text) {
      parts.push(h("div", { class: "keyed" }, h("span", { class: "label" }, "You wrote"), h("p", { class: "echo" }, slide.text)));
    }

    if (mark) parts.push(h("p", { class: `verdict ${mark.tone} rise`, "aria-live": "polite" }, mark.word));
    if (check.kind === "self") {
      parts.push(labelled("Criterion", slide.outcome?.criterion ?? null));
    } else if (check.kind === "exact" && mark?.tone !== "met") {
      parts.push(labelled("Answer", answer));
    }
    parts.push(nextButton("Next", () => void forward()), errorSlot());
    return parts.filter((node) => node != null);
  }

  function askBody(slide: AskSlide): HTMLElement[] {
    const check = slide.step.check;
    const parts: (HTMLElement | null)[] = [];
    const keep = (event: Event) => {
      slide.text = (event.target as HTMLInputElement | HTMLTextAreaElement).value;
    };

    if (check.kind === "exact") {
      parts.push(
        h("input", {
          class: "line field",
          "aria-label": "Answer",
          value: slide.text,
          autocomplete: "off",
          autocapitalize: "off",
          spellcheck: "false",
          oninput: keep,
          onkeydown: onExactKey,
        }),
      );
    } else if (check.kind === "self") {
      const area = h("textarea", {
        class: "writing field",
        "aria-label": "Answer",
        rows: "1",
        value: slide.text,
        disabled: slide.phase === "rate",
        oninput: keep,
        onkeydown: onWriteKey,
      });
      // A writing area grows with its text instead of scrolling inside a two-line box.
      area.addEventListener("input", () => fit(area));
      parts.push(area);
    } else if (check.kind === "choice") {
      const shown = slide.phase === "revealed" ? (slide.outcome?.criterion ?? null) : null;
      parts.push(
        h(
          "div",
          { class: "choices", role: "group", "aria-label": "Choices" },
          ...check.choices.map((option, n) => {
            const right = shown != null && same(option, shown);
            return h(
              "button",
              {
                type: "button",
                class: cx(slide.picked === option && "picked", right && "right"),
                "data-option": option,
                "data-live": true,
                "aria-keyshortcuts": n < 9 ? String(n + 1) : null,
                disabled: busy,
                onclick: () => void send({ choice: option }),
              },
              n < 9 ? key(String(n + 1)) : null,
              h("span", {}, option),
              right ? h("span", { class: "label" }, "answer") : null,
            );
          }),
        ),
      );
    }

    if (slide.phase === "rate") {
      parts.push(
        labelled("Criterion", slide.outcome?.criterion ?? null),
        h("p", { class: "quiet ask-rate" }, "Did your answer meet it?"),
        h("div", { class: "actions rate" }, rateButton("1", 1, "Correct"), rateButton("2", 0.5, "Partly"), rateButton("3", -1, "Missed")),
      );
    } else if (check.kind === "exact" || check.kind === "self") {
      const self = check.kind === "self";
      if (slide.phase === "revealed") {
        parts.push(labelled(self ? "Criterion" : "Answer", answerLine(slide)));
      }
      parts.push(
        h(
          "div",
          { class: "actions" },
          h(
            "button",
            {
              type: "button",
              class: "primary",
              "aria-keyshortcuts": self ? "Meta+Enter Control+Enter" : "Enter",
              "data-live": true,
              disabled: busy,
              onclick: () => void send({}),
            },
            self ? "Compare " : "Check ",
            self ? key(mod) : null,
            key("↵"),
          ),
          slide.phase === "ask"
            ? h(
                "button",
                { type: "button", class: "text", "data-live": true, disabled: busy, onclick: () => void send({ revealed: true }) },
                self ? "Show criterion" : "Show answer",
              )
            : null,
        ),
      );
    } else if (check.kind === "choice" && slide.phase === "ask") {
      parts.push(
        h(
          "div",
          { class: "actions" },
          h("button", { type: "button", class: "text", "data-live": true, disabled: busy, onclick: () => void send({ revealed: true }) }, "Show answer"),
        ),
      );
    }
    parts.push(errorSlot());
    return parts.filter((node) => node != null);
  }

  // ---- pieces -----------------------------------------------------------------------------

  // An accepted answer or a criterion is plain text from the question's header.
  function labelled(label: string, text: string | null): HTMLElement | null {
    if (!text) return null;
    return h("div", { class: "keyed" }, h("span", { class: "label" }, label), h("article", { class: "paper answer" }, h("p", {}, text)));
  }

  function pips(filled: number): HTMLElement {
    return h(
      "span",
      { class: "pips", role: "img", "aria-label": `${filled} of ${PASSES} correct` },
      ...Array.from({ length: PASSES }, (_, n) => h("span", { class: cx("pip", n < filled && "on") })),
    );
  }

  function key(binding: string): HTMLElement {
    return h("kbd", { "aria-hidden": "true" }, binding);
  }

  function eyebrow(slide: AskSlide): HTMLElement {
    const teach = slide.step.kind === "teach";
    return h(
      "div",
      { class: "eyebrow" },
      h(
        "span",
        { class: "where" },
        h("span", { class: "title" }, slide.step.title),
        h("span", { class: "status" }, teach ? "Learning" : "Review"),
        teach ? pips(progressOf(slide)) : null,
      ),
      slide.step.lesson
        ? h(
            "button",
            { type: "button", class: "text lesson", "aria-keyshortcuts": "Meta+L Control+L", onclick: () => openLesson() },
            "Lesson ",
            key(`${mod}L`),
          )
        : null,
    );
  }

  function nextButton(label: string, action: () => void): HTMLElement {
    return h(
      "div",
      { class: "actions" },
      h("button", { type: "button", class: "primary", "aria-keyshortcuts": "Enter", "data-live": true, disabled: busy, onclick: action }, `${label} `, key("↵")),
    );
  }

  function rateButton(binding: string, score: number, label: string): HTMLElement {
    return h(
      "button",
      { type: "button", "aria-keyshortcuts": binding, "data-live": true, disabled: busy, onclick: () => void send({ score }) },
      key(binding),
      ` ${label}`,
    );
  }

  function errorSlot(): HTMLElement {
    return h("p", { class: "error", role: "alert", hidden: true });
  }

  function fit(area: HTMLTextAreaElement) {
    area.style.height = "auto";
    area.style.height = `${area.scrollHeight}px`;
  }

  // ---- text -------------------------------------------------------------------------------

  function verdict(result: Outcome): { word: string; tone: "met" | "part" | "miss" } {
    if (result.correct === true) return { word: "Correct", tone: "met" };
    if (result.correct === false) return { word: "Missed", tone: "miss" };
    const score = result.score ?? 0;
    if (score >= 1) return { word: "Correct", tone: "met" };
    if (score > 0) return { word: "Partly", tone: "part" };
    return { word: "Missed", tone: "miss" };
  }

  function same(left: string, right: string): boolean {
    const fold = (value: string) => value.trim().toLowerCase().replace(/\s+/g, " ");
    return fold(left) === fold(right);
  }

  // The criterion for an exact check lists every accepted string. One is enough to read.
  function answerLine(slide: AskSlide): string | null {
    const text = slide.outcome?.criterion;
    if (!text) return null;
    if (slide.step.check.kind === "exact") return text.split("\n")[0] ?? text;
    return text;
  }

  function progressOf(slide: AskSlide): number {
    // A counted success adds one. A logged miss takes the latest one back.
    const score = slide.phase === "result" && slide.outcome?.logged ? (slide.outcome.score ?? 0) : 0;
    const change = score > 0 ? 1 : score < 0 ? -1 : 0;
    return Math.max(0, Math.min(PASSES, slide.step.successes + change));
  }

  function dueFor(topicId: string): number | null {
    const topic = topics.find((item) => item.id === topicId);
    return topic ? daysUntilDue(topic, retention) : null;
  }

  function titleOf(topicId: string): string {
    return topics.find((item) => item.id === topicId)?.title ?? topicId;
  }

  function scheduleNote(slide: AskSlide): string | null {
    const result = slide.outcome;
    if (!result || !result.logged) return null;
    const due = slide.settled ? dueFor(slide.step.topic) : null;
    if (slide.step.kind === "teach") {
      const done = progressOf(slide);
      if (done >= PASSES) return due != null && due > 0 ? `Learned. Back for review ${dueIn(due)}.` : "Learned.";
      if ((result.score ?? 0) > 0) {
        return done === PASSES - 1 ? "One more correct answer and this is learned." : `${PASSES - done} more correct answers to learn this.`;
      }
      return slide.step.successes > 0 ? "A miss takes back one correct answer." : `${PASSES} correct answers to learn this.`;
    }
    if (due == null) return null;
    return due > 0 ? `Next review ${dueIn(due)}.` : "Still due. It will come around again.";
  }

  function refreshedNote(slide: AskSlide): string | null {
    const others = slide.step.refreshes.filter((id) => id !== slide.step.topic);
    if (!others.length) return null;
    return `Also refreshes ${others.map(titleOf).join(", ")}.`;
  }

  // ---- the host ---------------------------------------------------------------------------

  function anticipate(afterId: string) {
    const pending = loadStep();
    upcoming = pending;
    void pending
      .then((next) => {
        if (!alive || upcoming !== pending) return;
        const index = slides.findIndex((item) => item.id === afterId);
        const slide = slides[index];
        if (!slide || slide.kind !== "ask" || slide.opened) return;
        slide.opened = true;
        upcoming = null;
        insert(index + 1, ...cardsFor(next));
      })
      .catch((reason) => {
        if (!alive || upcoming !== pending) return;
        upcoming = null;
        showError(explain(reason));
      });
  }

  async function forward() {
    if (busy) return;
    if (at < slides.length - 1) {
      go(at + 1);
      return;
    }
    const slide = slides[at];
    if (!slide || slide.kind !== "ask" || slide.phase !== "result" || slide.opened) return;
    slide.opened = true;
    const pending = upcoming;
    upcoming = null;
    setBusy(true);
    showError(null);
    try {
      const next = await (pending ?? loadStep());
      if (!alive) return;
      const first = slides.length;
      insert(first, ...cardsFor(next));
      go(first);
    } catch (reason) {
      slide.opened = false;
      showError(explain(reason));
    } finally {
      setBusy(false);
    }
  }

  async function send(extra: { revealed?: boolean; score?: number | null; choice?: string | null }) {
    const slide = focusedAsk();
    if (!slide || busy) return;
    if (extra.choice) {
      slide.picked = extra.choice;
      syncPicked(slide);
    }
    setBusy(true);
    showError(null);
    try {
      const result = await submitAttempt({
        questionId: slide.step.questionId,
        revealed: extra.revealed ?? false,
        text: slide.text.trim() ? slide.text.trim() : null,
        choice: extra.choice ?? null,
        score: extra.score ?? null,
      });
      if (!alive) return;
      slide.outcome = result;
      if (result.logged) {
        slide.phase = "result";
        slide.content?.setDone(true);
        paint(slide);
        anticipate(slide.id);
        void onlogged()
          .then(() => {
            slide.settled = true;
            syncSchedule(slide);
          })
          .catch((reason) => showError(explain(reason)));
      } else if (extra.revealed) {
        slide.phase = "revealed";
        paint(slide);
      } else if (slide.step.check.kind === "self") {
        slide.phase = "rate";
        paint(slide);
      }
      focusField();
    } catch (reason) {
      slide.picked = null;
      syncPicked(slide);
      showError(explain(reason));
    } finally {
      setBusy(false);
    }
  }

  // ---- input ------------------------------------------------------------------------------

  function typing(target: EventTarget | null): boolean {
    if (!(target instanceof HTMLElement)) return false;
    if (target.isContentEditable) return true;
    if (target instanceof HTMLTextAreaElement || target instanceof HTMLInputElement) return !target.disabled;
    return false;
  }

  // Up and down leave a writing area only from its first or last line, so the arrows still edit.
  function fieldAllowsMove(target: EventTarget | null, dir: -1 | 1): boolean {
    if (!(target instanceof HTMLTextAreaElement) || target.disabled) return true;
    const start = target.selectionStart ?? 0;
    const end = target.selectionEnd ?? 0;
    if (dir < 0) return start === 0 && end === 0;
    return start === target.value.length && end === target.value.length;
  }

  function onExactKey(event: KeyboardEvent) {
    if (event.key === "Enter" && !event.metaKey && !event.ctrlKey && !event.altKey && !event.isComposing) {
      event.preventDefault();
      void send({});
    }
  }

  function onWriteKey(event: KeyboardEvent) {
    if (event.key === "Enter" && (event.metaKey || event.ctrlKey) && !event.altKey && !event.isComposing) {
      event.preventDefault();
      void send({});
    }
  }

  function onKey(event: KeyboardEvent) {
    if (event.repeat || event.altKey || event.isComposing) return;
    const key = event.key;
    const withMod = event.metaKey || event.ctrlKey;
    const target = event.target;
    const inField = typing(target);

    if (withMod) {
      if (isLessonKey(key)) {
        if (!busy && openLesson()) event.preventDefault();
        return;
      }
      if (key === "Enter") {
        const live = focusedAsk();
        if (live && live.step.check.kind === "self" && (live.phase === "ask" || live.phase === "revealed") && !busy) {
          event.preventDefault();
          void send({});
        }
      }
      return;
    }

    const dir = feedMove(key, inField);
    if (dir && fieldAllowsMove(target, dir)) {
      if (canMove(dir)) {
        event.preventDefault();
        if (!busy) {
          if (dir < 0) backward();
          else void forward();
        }
        return;
      }
      if (key.length > 1) {
        event.preventDefault();
        return;
      }
      // j or k at the edge of the reel falls through: it may name a choice.
    }
    if (inField || busy) return;
    if (target instanceof HTMLButtonElement && (key === "Enter" || key === " ")) return;

    const here = slides[at];
    if (here && isContinueKey(key)) {
      if (here.kind === "lesson") {
        event.preventDefault();
        void continueFromLesson(here);
        return;
      }
      if (here.kind === "ask" && here.phase === "result") {
        event.preventDefault();
        void forward();
        return;
      }
    }
    const live = focusedAsk();
    if (!live) return;
    if (key === "Enter" && (live.phase === "ask" || live.phase === "revealed") && live.step.check.kind === "exact") {
      event.preventDefault();
      void send({});
      return;
    }
    if (live.phase === "rate") {
      const score = rateForKey(key);
      if (score == null) return;
      event.preventDefault();
      void send({ score });
      return;
    }
    if ((live.phase === "ask" || live.phase === "revealed") && live.step.check.kind === "choice") {
      const option = choiceForKey(key, live.step.check.choices);
      if (option == null) return;
      event.preventDefault();
      void send({ choice: option });
    }
  }

  // Trackpad and wheel. A card scrolls natively, with inertia. A gesture that starts at the
  // edge of the card, or on a card that does not overflow, is a page turn: it is claimed, so
  // nothing rubber-bands, and it turns one page once it shows intent. Momentum events keep
  // arriving for a second after a flick, so a new gesture is told apart by silence, a change
  // of direction, or a jump in speed, never by a quiet timer alone.
  const GAP = 160;
  const INTENT = 40;
  let lastTime = 0;
  let lastAbs = 0;
  let lastSign = 0;
  let turnedAt = -1000;
  let claimed = false;
  let spent = false;
  let sum = 0;

  function onWheel(event: WheelEvent) {
    if (event.ctrlKey) return;
    const scale = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? reel.clientHeight : 1;
    const dy = event.deltaY * scale;
    const abs = Math.abs(dy);
    if (abs === 0 || Math.abs(event.deltaX) > abs) return;
    const now = event.timeStamp;
    const sign = dy > 0 ? 1 : -1;
    const jump = abs > lastAbs * 1.6 + 4 && now - turnedAt > 350;
    const fresh = now - lastTime > GAP || sign !== lastSign || jump;
    lastTime = now;
    lastAbs = abs;
    lastSign = sign;
    if (fresh) {
      const slide = slides[at]?.el;
      const atEdge =
        !slide || (sign > 0 ? slide.scrollTop + slide.clientHeight >= slide.scrollHeight - 2 : slide.scrollTop <= 0);
      claimed = atEdge;
      spent = false;
      sum = 0;
    }
    if (!claimed) return;
    event.preventDefault();
    if (spent || busy) return;
    sum += dy;
    if (Math.abs(sum) < INTENT) return;
    spent = true;
    turnedAt = now;
    if (sum > 0) void forward();
    else backward();
  }

  let startY = 0;
  function onTouchStart(event: TouchEvent) {
    startY = event.changedTouches[0]?.clientY ?? 0;
  }
  function onTouchEnd(event: TouchEvent) {
    const y = event.changedTouches[0]?.clientY ?? startY;
    const dy = startY - y;
    if (Math.abs(dy) < 48 || busy) return;
    if (dy > 0) void forward();
    else backward();
  }

  window.addEventListener("keydown", onKey, true);
  reel.addEventListener("wheel", onWheel, { passive: false, capture: true });
  reel.addEventListener("touchstart", onTouchStart, { passive: true });
  reel.addEventListener("touchend", onTouchEnd);

  // ---- start ------------------------------------------------------------------------------

  void (async () => {
    try {
      const next = await loadStep();
      if (!alive) return;
      insert(0, ...cardsFor(next));
      syncError();
      focusField();
    } catch (reason) {
      if (alive) showError(explain(reason));
    }
  })();

  return {
    el: study,
    update(view) {
      retention = view.retention;
      topics = view.topics;
      for (const slide of slides) {
        if (slide.kind === "empty") paint(slide);
        else if (slide.kind === "ask") syncSchedule(slide);
      }
    },
    destroy() {
      alive = false;
      window.removeEventListener("keydown", onKey, true);
      for (const slide of slides) slide.content?.unmount();
      reel.removeEventListener("wheel", onWheel, { capture: true });
      reel.removeEventListener("touchstart", onTouchStart);
      reel.removeEventListener("touchend", onTouchEnd);
      study.remove();
    },
  };
}
