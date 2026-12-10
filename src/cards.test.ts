import { expect, test } from "vitest";
import { type AskCard, cardsFor, progressOf, scheduleNote, verdict } from "./cards";
import type { Outcome, Step, TopicCard } from "./types";

const step: Step = {
  kind: "teach",
  showLesson: true,
  hasLesson: true,
  topic: "fifth",
  title: "The fifth",
  lessonPath: "topics/fifth/topic.mdx",
  questionId: "fifth/01",
  promptPath: "topics/fifth/questions/01.mdx",
  check: { kind: "exact" },
  refreshes: [],
  successes: 1,
  attempts: 1,
  passes: 3,
};

const topics: TopicCard[] = [
  { id: "fifth", title: "The fifth", status: "learning", dueInDays: 2, successes: 1, attempts: 1 },
  { id: "octave", title: "The octave", status: "due", dueInDays: 0, successes: 3, attempts: 3 },
];

function answered(over: Partial<Step>, outcome: Partial<Outcome>): AskCard {
  const [card] = cardsFor({ ...step, showLesson: false, ...over });
  if (card.kind !== "ask") throw new Error("expected a question");
  const full: Outcome = { logged: true, rating: 3, correct: true, criterion: null, ...outcome };
  return { ...card, phase: "result", outcome: full, settled: true };
}

test("a new topic gets its lesson before its question", () => {
  expect(cardsFor(step).map((card) => card.kind)).toEqual(["lesson", "ask"]);
  expect(cardsFor({ ...step, showLesson: false }).map((card) => card.kind)).toEqual(["ask"]);
  expect(cardsFor({ ...step, hasLesson: false }).map((card) => card.kind)).toEqual(["ask"]);
  expect(cardsFor(null).map((card) => card.kind)).toEqual(["empty"]);
});

test("a verdict is right or wrong when the app can tell, and the rating when it cannot", () => {
  const outcome: Outcome = { logged: true, rating: 3, correct: true, criterion: null };
  expect(verdict(outcome).word).toBe("Correct");
  expect(verdict({ ...outcome, rating: 1, correct: false }).word).toBe("Missed");
  expect(verdict({ ...outcome, rating: 2, correct: null })).toEqual({ word: "Hard", tone: "part" });
  expect(verdict({ ...outcome, rating: 4, correct: null }).word).toBe("Easy");
});

test("a success adds one and a miss takes one back", () => {
  expect(progressOf(answered({}, {}))).toBe(2);
  expect(progressOf(answered({}, { rating: 1, correct: false }))).toBe(0);
  expect(progressOf(answered({ successes: 3 }, {}))).toBe(3);
  expect(progressOf(answered({}, { logged: false }))).toBe(1);
});

test("the note says what the attempt did to the schedule", () => {
  expect(scheduleNote(answered({}, {}), topics)).toBe("One more correct answer and this is learned.");
  expect(scheduleNote(answered({ successes: 0 }, {}), topics)).toBe("2 more correct answers to learn this.");
  expect(scheduleNote(answered({ successes: 2 }, {}), topics)).toBe("Learned. Back for review in about 2 days.");
  expect(scheduleNote(answered({}, { rating: 1, correct: false }), topics)).toBe(
    "A miss takes back one correct answer.",
  );
  expect(scheduleNote(answered({ kind: "review", refreshes: ["fifth", "octave"] }, {}), topics)).toBe(
    "Next review in about 2 days. Also reviews The octave.",
  );
  expect(scheduleNote(answered({}, { logged: false }), topics)).toBe("");
});
