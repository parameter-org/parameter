// The study session: a column of cards, read top to bottom. A lesson, then a question,
// then its verdict, and the scheduler's next piece below that. The column scrolls the
// way any page does, so a lesson taller than the window is simply scrolled. Moving on
// brings the next card to the top.
//
// Input is deliberately small. Enter moves on. A digit picks a choice or a rating. The
// platform key with L shows the lesson. Everything else is left to the page: arrows and
// the trackpad scroll, and a component in a lesson or a question gets the pointer on its
// own elements and can ask for the keyboard with `useKeys`.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AttemptContext, KeysContext, type Attempt, type KeyHandler, type Keys } from "./anneal";
import { explain, loadStep, submitAttempt } from "./api";
import { CourseContent } from "./content";
import { choiceForKey, dueIn, modifierLabel, ratingForKey, RATINGS } from "./text";
import type { Outcome, Rating, Step, TopicCard } from "./types";

const PASSES = 3;

type Phase = "ask" | "rate" | "revealed" | "result";

interface LessonCard {
  id: string;
  kind: "lesson";
  step: Step;
}

interface AskCard {
  id: string;
  kind: "ask";
  step: Step;
  phase: Phase;
  text: string;
  picked: string | null;
  outcome: Outcome | null;
  /** The lesson is open above the question. */
  lessonOpen: boolean;
  /** The course was re-read after this attempt, so the schedule on the card is current. */
  settled: boolean;
}

interface EmptyCard {
  id: string;
  kind: "empty";
}

type Card = LessonCard | AskCard | EmptyCard;

let serial = 0;
const uid = () => `card-${(serial += 1)}`;

// What comes after a verdict is the scheduler's next piece, not a list made in advance.
function cardsFor(next: Step | null): Card[] {
  if (!next) return [{ id: uid(), kind: "empty" }];
  const ask: AskCard = {
    id: uid(),
    kind: "ask",
    step: next,
    phase: "ask",
    text: "",
    picked: null,
    outcome: null,
    lessonOpen: false,
    settled: false,
  };
  return next.showLesson && next.lesson ? [{ id: uid(), kind: "lesson", step: next }, ask] : [ask];
}

function typing(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target.isContentEditable) return true;
  return (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement) && !target.disabled;
}

export interface SessionProps {
  retention: number;
  topics: TopicCard[];
  /** Called after each logged attempt, to re-read the course. */
  onLogged: () => Promise<void>;
}

export function Session({ topics, onLogged }: SessionProps) {
  const [cards, setCards] = useState<Card[]>([]);
  const [at, setAt] = useState(0);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // What the handlers below read. They are attached once and must see the latest state.
  const live = useRef({ cards, at, busy });
  live.current = { cards, at, busy };
  // Fetched while the verdict is up, so moving on does not wait on the round trip.
  const upcoming = useRef<Promise<Step | null> | null>(null);
  // The key handlers of the components on each card.
  const handlers = useRef(new Map<string, Set<KeyHandler>>());
  const elements = useRef(new Map<string, HTMLElement>());

  const patch = useCallback((id: string, change: Partial<AskCard>) => {
    setCards((all) => all.map((card) => (card.id === id && card.kind === "ask" ? { ...card, ...change } : card)));
  }, []);

  useEffect(() => {
    let current = true;
    loadStep().then(
      (next) => current && setCards(cardsFor(next)),
      (reason) => current && setError(explain(reason)),
    );
    return () => {
      current = false;
    };
  }, []);

  // Bring the current card to the top, and put the caret in its answer field.
  const currentId = cards[at]?.id;
  const currentPhase = cards[at]?.kind === "ask" ? (cards[at] as AskCard).phase : null;
  useEffect(() => {
    if (!currentId) return;
    const el = elements.current.get(currentId);
    el?.scrollIntoView({ behavior: "smooth", block: "start" });
  }, [currentId]);
  useEffect(() => {
    if (!currentId) return;
    const field = elements.current.get(currentId)?.querySelector<HTMLElement>(".field:not(:disabled)");
    field?.focus({ preventScroll: true });
  }, [currentId, currentPhase]);

  const forward = useCallback(async () => {
    const { cards, at, busy } = live.current;
    if (busy) return;
    if (at < cards.length - 1) {
      setAt(at + 1);
      return;
    }
    const card = cards[at];
    if (!card || card.kind !== "ask" || card.phase !== "result") return;
    const pending = upcoming.current;
    upcoming.current = null;
    setBusy(true);
    setError(null);
    try {
      const next = cardsFor(await (pending ?? loadStep()));
      setCards((all) => [...all, ...next]);
      setAt(cards.length);
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy(false);
    }
  }, []);

  const send = useCallback(
    async (id: string, extra: { revealed?: boolean; rating?: Rating; choice?: string }) => {
      const { cards, at, busy } = live.current;
      const card = cards[at];
      if (busy || !card || card.id !== id || card.kind !== "ask" || card.phase === "result") return;
      if (extra.choice) patch(id, { picked: extra.choice });
      setBusy(true);
      setError(null);
      try {
        const outcome = await submitAttempt({
          questionId: card.step.questionId,
          revealed: extra.revealed ?? false,
          text: card.text.trim() || null,
          choice: extra.choice ?? null,
          rating: extra.rating ?? null,
        });
        if (outcome.logged) {
          patch(id, { outcome, phase: "result" });
          upcoming.current = loadStep();
          upcoming.current.catch(() => {});
          onLogged().then(
            () => patch(id, { settled: true }),
            (reason) => setError(explain(reason)),
          );
        } else if (extra.revealed) {
          patch(id, { outcome, phase: "revealed" });
        } else if (card.step.check.kind === "self") {
          patch(id, { outcome, phase: "rate" });
        }
      } catch (reason) {
        patch(id, { picked: null });
        setError(explain(reason));
      } finally {
        setBusy(false);
      }
    },
    [onLogged, patch],
  );

  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if (event.defaultPrevented || event.repeat || event.altKey || event.isComposing) return;
      const { cards, at, busy } = live.current;
      const card = cards[at];
      if (!card) return;
      const inField = typing(event.target);
      const withMod = event.metaKey || event.ctrlKey;

      // A component on the current card gets the key first, unless someone is typing.
      if (!inField && !withMod) {
        for (const handler of handlers.current.get(card.id) ?? []) {
          if (handler(event) === true) {
            event.preventDefault();
            event.stopPropagation();
            return;
          }
        }
      }
      if (busy) return;

      if (withMod) {
        if (event.key.toLowerCase() === "l" && card.kind === "ask" && card.step.lesson) {
          event.preventDefault();
          patch(card.id, { lessonOpen: !card.lessonOpen });
        } else if (event.key === "Enter" && card.kind === "ask" && card.step.check.kind === "self" && card.phase !== "rate") {
          event.preventDefault();
          void send(card.id, {});
        }
        return;
      }
      if (inField) return;
      // A focused button answers to Enter and Space by itself.
      if (event.target instanceof HTMLButtonElement && (event.key === "Enter" || event.key === " ")) return;

      if (event.key === "Enter" && (card.kind === "lesson" || (card.kind === "ask" && card.phase === "result"))) {
        event.preventDefault();
        void forward();
        return;
      }
      if (card.kind !== "ask" || card.phase === "result") return;
      if (card.phase === "rate") {
        const rating = ratingForKey(event.key);
        if (rating == null) return;
        event.preventDefault();
        void send(card.id, { rating });
        return;
      }
      if (card.step.check.kind === "choice") {
        const choice = choiceForKey(event.key, card.step.check.choices);
        if (choice == null) return;
        event.preventDefault();
        void send(card.id, { choice });
      }
    }
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [forward, patch, send]);

  const keysFor = useCallback((id: string): Keys => {
    return {
      subscribe(handler) {
        const set = handlers.current.get(id) ?? new Set<KeyHandler>();
        handlers.current.set(id, set);
        set.add(handler);
        return () => set.delete(handler);
      },
    };
  }, []);

  return (
    <div className="study" aria-label="Study">
      {cards.map((card, index) => (
        <section
          key={card.id}
          className="card"
          ref={(el) => {
            if (el) elements.current.set(card.id, el);
            else elements.current.delete(card.id);
          }}
          // A card that is not the current one can be read and not answered.
          inert={index !== at}
        >
          <div className="work">
            <CardView
              card={card}
              topics={topics}
              busy={busy}
              keys={keysFor(card.id)}
              onForward={forward}
              onSend={send}
              onPatch={patch}
            />
            {index === at && error ? (
              <p className="error" role="alert">
                {error}
              </p>
            ) : null}
          </div>
        </section>
      ))}
      {!cards.length && error ? (
        <p className="error center" role="alert">
          {error}
        </p>
      ) : null}
    </div>
  );
}

interface CardProps {
  card: Card;
  topics: TopicCard[];
  busy: boolean;
  keys: Keys;
  onForward: () => void;
  onSend: (id: string, extra: { revealed?: boolean; rating?: Rating; choice?: string }) => void;
  onPatch: (id: string, change: Partial<AskCard>) => void;
}

function CardView(props: CardProps) {
  const { card, topics, busy, onForward } = props;
  if (card.kind === "empty") {
    const learned = topics.filter((topic) => topic.dueInDays != null).length;
    const waits = topics.map((topic) => topic.dueInDays).filter((wait): wait is number => wait != null && wait > 0);
    return (
      <>
        <p className="eyebrow">
          <span className="status">All caught up</span>
        </p>
        <h1 className="prompt">Nothing is due.</h1>
        {topics.length ? (
          <p className="quiet">
            {learned} of {topics.length} learned.{waits.length ? ` Next review ${dueIn(Math.min(...waits))}.` : ""}
          </p>
        ) : null}
      </>
    );
  }
  if (card.kind === "lesson") {
    return (
      <KeysContext.Provider value={props.keys}>
        <div className="eyebrow">
          <span className="where">
            <span className="status">Lesson</span>
          </span>
        </div>
        <h1 className="prompt">{card.step.title}</h1>
        <article className="paper">
          <CourseContent path={card.step.lessonPath} />
        </article>
        <NextButton label="Next" busy={busy} onClick={onForward} />
      </KeysContext.Provider>
    );
  }
  return <Ask {...props} card={card} />;
}

function Key({ children }: { children: string }) {
  return <kbd aria-hidden="true">{children}</kbd>;
}

function NextButton({ label, busy, onClick }: { label: string; busy: boolean; onClick: () => void }) {
  return (
    <div className="actions">
      <button type="button" className="primary" aria-keyshortcuts="Enter" disabled={busy} onClick={onClick}>
        {label} <Key>↵</Key>
      </button>
    </div>
  );
}

function Labelled({ label, text }: { label: string; text: string | null | undefined }) {
  if (!text) return null;
  return (
    <div className="keyed">
      <span className="label">{label}</span>
      <article className="paper answer">
        <p>{text}</p>
      </article>
    </div>
  );
}

const same = (left: string, right: string) => {
  const fold = (value: string) => value.trim().toLowerCase().replace(/\s+/g, " ");
  return fold(left) === fold(right);
};

function verdict(outcome: Outcome): { word: string; tone: "met" | "part" | "miss" } {
  if (outcome.correct === true) return { word: "Correct", tone: "met" };
  if (outcome.correct === false || outcome.rating === 1) return { word: "Missed", tone: "miss" };
  if (outcome.rating === 2) return { word: "Hard", tone: "part" };
  return { word: outcome.rating === 4 ? "Easy" : "Good", tone: "met" };
}

// A counted success adds one. A logged miss takes the latest one back.
function progressOf(card: AskCard): number {
  const rating = card.phase === "result" && card.outcome?.logged ? card.outcome.rating : null;
  const change = rating == null ? 0 : rating > 1 ? 1 : -1;
  return Math.max(0, Math.min(PASSES, card.step.successes + change));
}

function scheduleNote(card: AskCard, topics: TopicCard[]): string {
  const outcome = card.outcome;
  if (!outcome?.logged) return "";
  const titleOf = (id: string) => topics.find((topic) => topic.id === id)?.title ?? id;
  const due = card.settled ? (topics.find((topic) => topic.id === card.step.topic)?.dueInDays ?? null) : null;
  let note = "";
  if (card.step.kind === "teach") {
    const done = progressOf(card);
    if (done >= PASSES) note = due != null && due > 0 ? `Learned. Back for review ${dueIn(due)}.` : "Learned.";
    else if ((outcome.rating ?? 1) > 1) {
      note = done === PASSES - 1 ? "One more correct answer and this is learned." : `${PASSES - done} more correct answers to learn this.`;
    } else note = card.step.successes > 0 ? "A miss takes back one correct answer." : `${PASSES} correct answers to learn this.`;
  } else if (due != null) {
    note = due > 0 ? `Next review ${dueIn(due)}.` : "Still due. It will come around again.";
  }
  const others = card.step.refreshes.filter((id) => id !== card.step.topic);
  if (others.length && (outcome.rating ?? 1) > 1) note += ` Also reviews ${others.map(titleOf).join(", ")}.`;
  return note.trim();
}

function Ask({ card, topics, busy, keys, onForward, onSend, onPatch }: CardProps & { card: AskCard }) {
  const { step, phase } = card;
  const check = step.check;
  const mod = useMemo(modifierLabel, []);
  const teach = step.kind === "teach";
  const answer = check.kind === "exact" ? (card.outcome?.criterion?.split("\n")[0] ?? null) : (card.outcome?.criterion ?? null);
  const asking = phase === "ask" || phase === "revealed";

  // A custom check is a component in the prompt. Its report counts while this card is
  // the question being asked, and once.
  const attempt = useMemo<Attempt>(
    () => ({
      done: check.kind !== "custom" || phase === "result",
      submit: (rating) => onSend(card.id, { rating }),
    }),
    [card.id, check.kind, onSend, phase],
  );

  const area = useRef<HTMLTextAreaElement>(null);
  // A writing area grows with its text instead of scrolling inside a small box.
  useEffect(() => {
    if (!area.current) return;
    area.current.style.height = "auto";
    area.current.style.height = `${area.current.scrollHeight}px`;
  }, [card.text]);

  const mark = phase === "result" && card.outcome ? verdict(card.outcome) : null;
  const note = phase === "result" ? scheduleNote(card, topics) : "";

  return (
    <KeysContext.Provider value={keys}>
      <div className="eyebrow">
        <span className="where">
          <span className="title">{step.title}</span>
          <span className="status">{teach ? "Learning" : "Review"}</span>
          {teach ? (
            <span className="pips" role="img" aria-label={`${progressOf(card)} of ${PASSES} correct`}>
              {Array.from({ length: PASSES }, (_, n) => (
                <span key={n} className={n < progressOf(card) ? "pip on" : "pip"} />
              ))}
            </span>
          ) : null}
        </span>
        {step.lesson ? (
          <button
            type="button"
            className="text lesson"
            aria-keyshortcuts="Meta+L Control+L"
            aria-expanded={card.lessonOpen}
            onClick={() => onPatch(card.id, { lessonOpen: !card.lessonOpen })}
          >
            {card.lessonOpen ? "Hide lesson " : "Lesson "}
            <Key>{`${mod}L`}</Key>
          </button>
        ) : null}
      </div>

      {card.lessonOpen ? (
        <article className="paper aside-lesson">
          <CourseContent path={step.lessonPath} />
        </article>
      ) : null}

      <AttemptContext.Provider value={attempt}>
        <div className="prompt">
          <CourseContent path={step.promptPath} />
        </div>
      </AttemptContext.Provider>

      {check.kind === "exact" && phase !== "result" ? (
        <input
          className="line field"
          aria-label="Answer"
          value={card.text}
          autoComplete="off"
          autoCapitalize="off"
          spellCheck={false}
          onChange={(event) => onPatch(card.id, { text: event.target.value })}
          onKeyDown={(event) => {
            if (event.key === "Enter" && !event.metaKey && !event.ctrlKey && !event.nativeEvent.isComposing) {
              event.preventDefault();
              onSend(card.id, {});
            }
          }}
        />
      ) : null}

      {check.kind === "self" && phase !== "result" ? (
        <textarea
          ref={area}
          className="writing field"
          aria-label="Answer"
          rows={1}
          value={card.text}
          disabled={phase === "rate"}
          onChange={(event) => onPatch(card.id, { text: event.target.value })}
        />
      ) : null}

      {check.kind === "choice" ? (
        <div className={phase === "result" ? "choices settled" : "choices"} role="group" aria-label="Choices">
          {check.choices.map((option, n) => {
            const right = answer != null && same(option, answer);
            const picked = card.picked != null && same(option, card.picked);
            const settled = phase === "result";
            const classes = [picked && "picked", right && "right", settled && picked && !right && "wrong"].filter(Boolean).join(" ");
            return (
              <button
                key={option}
                type="button"
                className={classes}
                aria-keyshortcuts={n < 9 ? String(n + 1) : undefined}
                disabled={busy || settled}
                onClick={() => onSend(card.id, { choice: option })}
              >
                {settled ? (
                  <span className="mark" aria-hidden="true">
                    {right ? "✓" : picked ? "✗" : ""}
                  </span>
                ) : n < 9 ? (
                  <Key>{String(n + 1)}</Key>
                ) : null}
                <span>{option}</span>
                {settled && picked ? <span className="label">your pick</span> : null}
                {!settled && right ? <span className="label">answer</span> : null}
              </button>
            );
          })}
        </div>
      ) : null}

      {phase === "result" && check.kind !== "choice" && card.text ? (
        <div className="keyed">
          <span className="label">You wrote</span>
          <p className="echo">{card.text}</p>
        </div>
      ) : null}

      {mark ? (
        <p className={`verdict ${mark.tone} rise`} aria-live="polite">
          {mark.word}
        </p>
      ) : null}

      {phase === "rate" ? (
        <>
          <Labelled label="Criterion" text={card.outcome?.criterion} />
          <p className="quiet ask-rate">How did your answer compare?</p>
          <div className="actions rate">
            {RATINGS.map(({ rating, label }) => (
              <button
                key={rating}
                type="button"
                aria-keyshortcuts={String(rating)}
                disabled={busy}
                onClick={() => onSend(card.id, { rating })}
              >
                <Key>{String(rating)}</Key> {label}
              </button>
            ))}
          </div>
        </>
      ) : null}

      {phase === "revealed" && check.kind !== "choice" ? (
        <Labelled label={check.kind === "self" ? "Criterion" : "Answer"} text={answer} />
      ) : null}
      {phase === "result" && check.kind === "self" ? <Labelled label="Criterion" text={card.outcome?.criterion} /> : null}
      {phase === "result" && check.kind === "exact" && mark?.tone !== "met" ? <Labelled label="Answer" text={answer} /> : null}

      {asking && (check.kind === "exact" || check.kind === "self") ? (
        <div className="actions">
          <button
            type="button"
            className="primary"
            aria-keyshortcuts={check.kind === "self" ? "Meta+Enter Control+Enter" : "Enter"}
            disabled={busy}
            onClick={() => onSend(card.id, {})}
          >
            {check.kind === "self" ? "Compare " : "Check "}
            {check.kind === "self" ? <Key>{mod}</Key> : null}
            <Key>↵</Key>
          </button>
          {phase === "ask" ? (
            <button type="button" className="text" disabled={busy} onClick={() => onSend(card.id, { revealed: true })}>
              {check.kind === "self" ? "Show criterion" : "Show answer"}
            </button>
          ) : null}
        </div>
      ) : null}
      {phase === "ask" && check.kind === "choice" ? (
        <div className="actions">
          <button type="button" className="text" disabled={busy} onClick={() => onSend(card.id, { revealed: true })}>
            Show answer
          </button>
        </div>
      ) : null}

      {note ? <p className="quiet schedule">{note}</p> : null}
      {phase === "result" ? <NextButton label="Next" busy={busy} onClick={onForward} /> : null}
    </KeysContext.Provider>
  );
}
