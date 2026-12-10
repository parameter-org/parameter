// What a player provides to a course: the module a lesson or a question imports as
// "parameter". This is the one description of it, Player API 1. A player's module is
// checked against it, and a course lists this file in its tsconfig.json so an editor
// knows the types.
declare module "parameter" {
  /**
   * The four outcomes an answer ends in. Again is a miss: wrong, or would not come. Hard,
   * Good, and Easy are a recall, and say how hard it was.
   */
  export const Rating: { readonly Again: 1; readonly Hard: 2; readonly Good: 3; readonly Easy: 4 };
  export type Rating = 1 | 2 | 3 | 4;

  export interface Attempt {
    /** Report how this question went. It counts once, for the question on screen. */
    submit(rating: Rating): void;
    /** True once the question has been answered, and in a lesson, where nothing is rated. */
    done: boolean;
  }
  export function useAttempt(): Attempt;

  /**
   * Get key presses while this component's card is the current one, before the app's
   * own shortcuts. Return true to take the key. Typing in a text field is never passed on.
   */
  // biome-ignore lint/suspicious/noConfusingVoidType: a handler that returns nothing leaves the key to the app
  export function useKeys(handler: (event: KeyboardEvent) => boolean | void): void;
}

// What a component gets when it imports a file of the course that is not code.
// A stylesheet is put on the page, and its text is the default export.
declare module "*.css" {
  const css: string;
  export default css;
}

// A media file's default export is its address, for `src`.
declare module "*.svg" {
  const address: string;
  export default address;
}
declare module "*.png" {
  const address: string;
  export default address;
}
declare module "*.jpg" {
  const address: string;
  export default address;
}
declare module "*.jpeg" {
  const address: string;
  export default address;
}
declare module "*.gif" {
  const address: string;
  export default address;
}
declare module "*.webp" {
  const address: string;
  export default address;
}
declare module "*.mp3" {
  const address: string;
  export default address;
}
declare module "*.wav" {
  const address: string;
  export default address;
}
declare module "*.ogg" {
  const address: string;
  export default address;
}
declare module "*.m4a" {
  const address: string;
  export default address;
}
declare module "*.mp4" {
  const address: string;
  export default address;
}
declare module "*.webm" {
  const address: string;
  export default address;
}
