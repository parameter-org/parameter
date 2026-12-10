// The few places the screen turns a number or a key into words.

import type { Rating } from "./types";

/** A rough, human phrase for a wait measured in days. */
export function dueIn(daysAhead: number): string {
  const hours = daysAhead * 24;
  if (hours < 1) return "within the hour";
  if (hours < 1.5) return "in about an hour";
  if (hours < 20) return `in about ${Math.round(hours)} hours`;
  if (daysAhead < 1.5) return "in about a day";
  if (daysAhead < 13.5) return `in about ${Math.round(daysAhead)} days`;
  if (daysAhead < 56) return `in about ${Math.round(daysAhead / 7)} weeks`;
  return `in about ${Math.round(daysAhead / 30)} months`;
}

/** The four ratings, in the order of their keys. */
export const RATINGS: { rating: Rating; label: string }[] = [
  { rating: 1, label: "Again" },
  { rating: 2, label: "Hard" },
  { rating: 3, label: "Good" },
  { rating: 4, label: "Easy" },
];

export function ratingForKey(key: string): Rating | null {
  return RATINGS.find((item) => String(item.rating) === key)?.rating ?? null;
}

// Position wins over a choice whose text is that digit, so the printed number is the contract.
// A one-character choice still answers to itself, so F, G, and B do not need the number.
export function choiceForKey(key: string, choices: readonly string[]): string | null {
  if (key.length !== 1) return null;
  const index = key >= "1" && key <= "9" ? Number(key) - 1 : -1;
  if (index >= 0 && index < choices.length) return choices[index];
  const letter = key.toLowerCase();
  const matches = choices.filter((choice) => choice.trim().toLowerCase() === letter);
  return matches.length === 1 ? matches[0] : null;
}

export function modifierLabel(): string {
  return /mac|iphone|ipad/i.test(navigator.userAgent) ? "⌘" : "Ctrl";
}

/**
 * Whether a link leads out of the app: to the web, or to a mail or phone address.
 * The app opens these in the browser. A course cannot link to anything else but a
 * place on the same card, `#name`.
 */
export function leadsOutside(address: string): boolean {
  return /^(https?:\/\/|mailto:|tel:)/i.test(address);
}
