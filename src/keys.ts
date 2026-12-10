// Position wins over a choice whose text is that digit, so the printed number is the contract.
// A one-character choice still answers to itself, so F, G, and B do not need the number.
export function choiceForKey(key: string, choices: readonly string[]): string | null {
  if (key.length !== 1) return null;
  const index = key >= "1" && key <= "9" ? Number(key) - 1 : -1;
  if (index >= 0 && index < choices.length) return choices[index];
  const letter = key.toLowerCase();
  let match: string | null = null;
  for (const choice of choices) {
    if (choice.trim().toLowerCase() !== letter) continue;
    if (match !== null) return null;
    match = choice;
  }
  return match;
}

export function rateForKey(key: string): number | null {
  if (key === "1") return 1;
  if (key === "2") return 0.5;
  if (key === "3") return -1;
  return null;
}

// Enter and Space move on from a lesson or a verdict. Nothing horizontal: the reel is one axis.
export function isContinueKey(key: string): boolean {
  return key === "Enter" || key === " ";
}

// With the platform modifier: jump to the lesson, or back to the question from it.
export function isLessonKey(key: string): boolean {
  return key.length === 1 && key.toLowerCase() === "l";
}

// One card per viewport. Up is the previous card, down the next. j/k are vim and only
// work outside a text field, so a letter never navigates while someone is typing.
export function feedMove(key: string, inField: boolean): -1 | 1 | null {
  if (key === "ArrowUp") return -1;
  if (key === "ArrowDown") return 1;
  if (inField || key.length !== 1) return null;
  const name = key.toLowerCase();
  if (name === "k") return -1;
  if (name === "j") return 1;
  return null;
}

export function modifierLabel(): string {
  if (typeof navigator === "undefined") return "⌘";
  const platform = (navigator as { userAgentData?: { platform?: string } }).userAgentData?.platform ?? navigator.platform ?? "";
  return /mac|iphone|ipad/i.test(platform) ? "⌘" : "Ctrl";
}
