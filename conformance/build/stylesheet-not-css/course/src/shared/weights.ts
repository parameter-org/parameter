export type Pan = "left" | "right";

export function heavier(left: number, right: number): Pan {
  return left >= right ? "left" : "right";
}
