// What the app provides to a course. This file is for the editor. The app does not read it.
declare module "anneal" {
  export interface Attempt {
    /** Report the result of this question: a number from -1 to 1 and not 0. Above 0 is a pass. */
    submit(score: number): void;
    /** True once the question has been answered, and in a lesson, where nothing is scored. */
    done: boolean;
  }
  export function useAttempt(): Attempt;
}
