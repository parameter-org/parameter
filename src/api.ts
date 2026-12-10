// The commands of the app's own process. A course is opened once, and every command
// after that works on the open course. The page never names a folder.

import { invoke } from "@tauri-apps/api/core";
import type { CourseBody, CourseDiagnostic, CourseSnapshot, Outcome, Reply, Step } from "./types";

export function explain(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Something in the course folder could not be read.";
}

export function inTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/** Open a course that ships with the app. Returns what the pass over it found. */
export function openExample(name: string): Promise<CourseDiagnostic[]> {
  return invoke<CourseDiagnostic[]>("open_example", { name });
}

export function loadCourse(): Promise<CourseSnapshot> {
  return invoke<CourseSnapshot>("course_snapshot");
}

export function loadStep(): Promise<Step | null> {
  return invoke<Step | null>("current_step");
}

export function submitAttempt(reply: Reply): Promise<Outcome> {
  return invoke<Outcome>("submit_attempt", { reply });
}

/** Every MDX file of the open course: each lesson, prompt, and snippet, without its header. */
export function courseMdx(): Promise<CourseBody[]> {
  return invoke<CourseBody[]>("course_mdx");
}

/** Hand over the compiled MDX. The process links it and compiles the components. Returns what failed. */
export function courseBuild(compiled: { path: string; code: string }[]): Promise<CourseDiagnostic[]> {
  return invoke<CourseDiagnostic[]>("course_build", { compiled });
}

export function registerAppModules(modules: Record<string, string[]>): Promise<void> {
  return invoke<void>("register_app_modules", { modules });
}

export function smokeEnabled(): Promise<boolean> {
  return invoke<boolean>("smoke_enabled");
}

export function smokeReport(passed: boolean, report: string): Promise<void> {
  return invoke<void>("smoke_report", { passed, report });
}
