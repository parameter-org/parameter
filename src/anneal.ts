// The module a course imports as "anneal". It is the whole surface between course code
// and the app, so it is small on purpose: a question's component reports one score.

import { createContext, useContext } from "react";

export interface Attempt {
  /** Report the result of this question: a number from -1 to 1 and not 0. Above 0 is a pass. */
  submit(score: number): void;
  /** True once the question has been answered, and in a lesson, where nothing is scored. */
  done: boolean;
}

const NO_ATTEMPT: Attempt = { submit() {}, done: true };

export const AttemptContext = createContext<Attempt>(NO_ATTEMPT);

export function useAttempt(): Attempt {
  return useContext(AttemptContext);
}

/** What course code receives for `import ... from "anneal"`. */
export const courseModule = { useAttempt };
