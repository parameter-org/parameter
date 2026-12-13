// What a player provides to a course: the module a lesson, a question, or a component
// imports as "parameter". The player implements it; this package only describes it. This is the one description of it, from the player specification,
// published as @parameter-org/types at the version of Parameter it belongs to. A player's module is checked against it, and a course lists the
// package in its tsconfig.json's `types` so an editor knows the types.
declare module "parameter" {
  /**
   * What a question observed about an answer. Whether it passed is worked out from the
   * score and the question's `pass` mark, which is the author's, in the question's header.
   */
  export interface Result {
    /** From 0 to 1. A question that only knows right from wrong gives 0 or 1. */
    score: number;
    /** What the learner did, as text, for the log: the option they picked, say. */
    response?: string;
  }

  /** The question on screen, as a component in it sees it. */
  export interface Question {
    /** Answer the question on screen with a result. The first answer counts, and any other is ignored. */
    answer(result: Result): void;
    /** True once the question has been answered, by any means, and always in a lesson, where nothing is asked. */
    answered: boolean;
  }
  export function useQuestion(): Question;

  /**
   * Get key presses while this component's card is the current one, before the player's
   * own shortcuts. Return true to take the key. Typing in a text field is never passed on.
   */
  // biome-ignore lint/suspicious/noConfusingVoidType: a handler that returns nothing leaves the key to the app
  export function useKeys(handler: (event: KeyboardEvent) => boolean | void): void;

  // The question elements. A question's own file, `question.mdx`, imports them and writes
  // their attributes out as literals, so the answer is read from the file and graded the
  // same way in every player. Nothing else uses them: a component that wants to answer
  // calls `useQuestion().answer` instead.

  /** The learner picks one of the `<Option>`s inside it. It takes no props. */
  export function Choice(props: { children: import("react").ReactNode }): import("react").ReactElement;

  /**
   * One option of a `<Choice>`. It holds what a body holds: Markdown, images,
   * paragraphs, and components. Exactly one option of a choice is `correct`.
   */
  export function Option(props: { correct?: true; children?: import("react").ReactNode }): import("react").ReactElement;

  /**
   * A text field, in a sentence or on its own line. `answer` is each way the answer may be
   * written: a typed answer matches one when it is equal once both are trimmed, have their
   * runs of whitespace made one space, and are made lowercase.
   */
  export function Input(props: { answer: string | readonly string[] }): import("react").ReactElement;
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
