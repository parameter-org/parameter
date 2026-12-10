// Builds the open course, once.
//
// The app builds a course the first time it sees it and keeps the result. The key is a
// fingerprint of every file in the course, so an edit to any file builds again and an
// unchanged course opens without building. A body that fails to build is reported with
// its file, before the first lesson, in the same list as the course's other problems.

import * as esbuild from "esbuild-wasm";
import wasmURL from "esbuild-wasm/esbuild.wasm?url";
import { buildRead, buildWrite, courseBodies, courseFile, courseFingerprint } from "./api";
import { buildCourse, type Built, type ReadFile } from "./build";
import { setBuilt } from "./content";
import type { CourseDiagnostic } from "./types";

// Changes when the builder changes what it produces, so an old build is not reused.
const BUILDER = "b1";

let started: Promise<void> | null = null;
function bundler(): Promise<typeof esbuild> {
  started ??= esbuild.initialize({ wasmURL });
  return started.then(() => esbuild);
}

const read: ReadFile = async (path) => {
  const file = await courseFile(path);
  return { path: file.path, bytes: new Uint8Array(file.bytes) };
};

/** Make every lesson and prompt of the open course ready to show. Returns what failed. */
export async function prepareCourse(): Promise<CourseDiagnostic[]> {
  const key = `${BUILDER}-${await courseFingerprint()}`;
  const kept = await buildRead(key);
  if (kept) {
    try {
      setBuilt(JSON.parse(kept) as Record<string, Built>);
      return [];
    } catch {
      // A build that cannot be read is built again.
    }
  }
  const { built, failures } = await buildCourse(await bundler(), read, await courseBodies());
  if (failures.length) {
    return failures.map((failure) => ({ severity: "error", message: failure.message, path: failure.path }));
  }
  setBuilt(built);
  await buildWrite(key, JSON.stringify(built));
  return [];
}
