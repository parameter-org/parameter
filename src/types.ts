export type Status = "locked" | "new" | "learning" | "due" | "retained";

/** An FSRS rating: 1 Again, 2 Hard, 3 Good, 4 Easy. Again is a miss, and the rest are a recall. */
export type Rating = 1 | 2 | 3 | 4;

export interface TopicCard {
  /** The topic's name. */
  id: string;
  title: string;
  status: Status;
  recall: number | null;
  /** Days until this topic is due. Zero when it is due now. Null until it is learned. */
  dueInDays: number | null;
  successes: number;
  attempts: number;
}

export interface CourseDiagnostic {
  severity: "error" | "warning";
  message: string;
  path: string | null;
}

export interface CourseSnapshot {
  root: string;
  title: string;
  retention: number;
  topics: TopicCard[];
}

export type CheckView = { kind: "exact" } | { kind: "choice"; choices: string[] } | { kind: "self" } | { kind: "custom" };

/** One lesson, prompt, or snippet to compile: the file it is in, and its MDX without the header. */
export interface CourseBody {
  path: string;
  source: string;
}

export interface Step {
  kind: "teach" | "review";
  continuing: boolean;
  showLesson: boolean;
  topic: string;
  title: string;
  /** The lesson as MDX source, and the course path of the file it is in. */
  lesson: string;
  lessonPath: string;
  questionId: string;
  /** The prompt as MDX source, and the course path of the file it is in. */
  prompt: string;
  promptPath: string;
  check: CheckView;
  refreshes: string[];
  successes: number;
  attempts: number;
}

export interface Reply {
  questionId: string;
  revealed: boolean;
  text: string | null;
  choice: string | null;
  /** Set when the person or a component rated the answer. */
  rating: Rating | null;
}

export interface Outcome {
  logged: boolean;
  rating: Rating | null;
  correct: boolean | null;
  criterion: string | null;
}
