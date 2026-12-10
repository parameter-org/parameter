// What the app provides to a course: the module a lesson or a question imports as "anneal".
// This is the one description of it. The app's own module is checked against it, and a
// course lists this file in its tsconfig.json so an editor knows the types.
declare module "anneal" {
  /** The four FSRS ratings. Again is a miss. The other three are a recall, and say how hard it was. */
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
