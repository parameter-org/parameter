// The module a course imports as "parameter". It is the whole surface between course code
// and the app, so it is small on purpose: a question reports a rating, and a component
// can ask for the keyboard.

import { createContext, useContext, useEffect, useRef } from "react";

/** The four outcomes, Player API 1. Again is a miss. The other three are a recall, and say how hard it was. */
export const Rating = { Again: 1, Hard: 2, Good: 3, Easy: 4 } as const;
export type Rating = (typeof Rating)[keyof typeof Rating];

export interface Attempt {
  /** Report how this question went. It counts once, for the question on screen. */
  submit(rating: Rating): void;
  /** True once the question has been answered, and in a lesson, where nothing is rated. */
  done: boolean;
}

export const AttemptContext = createContext<Attempt>({ submit() {}, done: true });

export function useAttempt(): Attempt {
  return useContext(AttemptContext);
}

/** Gets a key press. Returning true takes the key, and the app does nothing with it. */
// biome-ignore lint/suspicious/noConfusingVoidType: a handler that returns nothing leaves the key to the app
export type KeyHandler = (event: KeyboardEvent) => boolean | void;

export interface Keys {
  /** Listen while the card this component is on is the current one. Returns how to stop. */
  subscribe(handler: KeyHandler): () => void;
}

export const KeysContext = createContext<Keys>({ subscribe: () => () => {} });

/**
 * Get key presses while this component's card is the current one, before the app's own
 * shortcuts. Typing in a text field is never passed on. The pointer and the trackpad need
 * no hook: a component gets those events on its own elements, as on any page.
 */
export function useKeys(handler: KeyHandler): void {
  const keys = useContext(KeysContext);
  const latest = useRef(handler);
  latest.current = handler;
  useEffect(() => keys.subscribe((event) => latest.current(event)), [keys]);
}

/**
 * What course code receives for `import ... from "parameter"`. `packages/course/parameter.d.ts` describes
 * that module to a course, and this has to be what it describes.
 */
export const courseModule: typeof import("parameter") = { Rating, useAttempt, useKeys };
