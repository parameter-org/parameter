// The commands of the app's own process. A course is opened once, and every command
// after that works on the open course. The page never names a folder.

import { invoke } from "@tauri-apps/api/core";
import type { CourseBody, CourseDiagnostic, CourseFile, CourseSnapshot, Outcome, Reply, Step } from "./types";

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

export function courseFile(path: string): Promise<CourseFile> {
  return invoke<CourseFile>("course_file", { path });
}

export function courseBodies(): Promise<CourseBody[]> {
  return invoke<CourseBody[]>("course_bodies");
}

export function courseFingerprint(): Promise<string> {
  return invoke<string>("course_fingerprint");
}

export function buildRead(key: string): Promise<string | null> {
  return invoke<string | null>("build_read", { key });
}

export function buildWrite(key: string, built: string): Promise<void> {
  return invoke<void>("build_write", { key, built });
}
