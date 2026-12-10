import type { Status } from "./types";

export function percent(value: number | null): string {
  if (value == null || Number.isNaN(value)) return "no memory";
  return `${Math.round(value * 100)}%`;
}

export function days(value: number | null): string {
  if (value == null || Number.isNaN(value)) return "—";
  return `${value.toFixed(1)} days`;
}

export function statusLabel(status: Status): string {
  switch (status) {
    case "locked":
      return "Locked";
    case "new":
      return "New";
    case "learning":
      return "Learning";
    case "due":
      return "Due";
    case "retained":
      return "Retained";
  }
}

export function folderName(path: string): string {
  const parts = path.split(/[/\\]/).filter(Boolean);
  return parts.at(-1) ?? path;
}

/**
 * Days until recall falls to the target. recall = exp(-elapsed / strength), so the
 * remaining time is strength * ln(recall / target). Null when there is no memory.
 */
export function daysUntilDue(card: { recall: number | null; strength: number | null }, target: number): number | null {
  if (card.recall == null || card.strength == null) return null;
  if (!Number.isFinite(card.recall) || !Number.isFinite(card.strength) || card.strength <= 0) return null;
  if (card.recall <= target) return 0;
  return card.strength * Math.log(card.recall / target);
}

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
