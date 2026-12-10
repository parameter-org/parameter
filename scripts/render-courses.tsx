// Builds and renders every lesson and question of a course, outside the app.
//
// `anneal-validate <course>` reads the headers and checks the links and the graph. It
// does not compile anything. This does: it runs the build the app runs when it opens a
// course, then renders each lesson and prompt once, so a syntax error, an import that
// leads nowhere, or a component that throws is found here and not in front of a learner.
//
//   npm run check:courses -- examples/intervals
//
// The build has the same two halves as in the app. MDX is compiled here, by the MDX
// project's compiler. The library links the result, compiles the components, and writes
// every module to a folder, which Node then imports.

import { compile } from "@mdx-js/mdx";
import { execFileSync } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import * as React from "react";
import { renderToString } from "react-dom/server";

const library = (...args: string[]) =>
  execFileSync("cargo", ["run", "-q", "-p", "anneal-core", "--bin", "anneal-validate", "--", ...args], {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "pipe"],
    maxBuffer: 256 * 1024 * 1024,
  });

const message = (reason: unknown) => (reason instanceof Error ? reason.message : String(reason));

// What a course gets for `anneal` here: a question that has not been answered, and a
// keyboard nobody is pressing.
const ANNEAL = `export const Rating = { Again: 1, Hard: 2, Good: 3, Easy: 4 };
export function useAttempt() { return { submit() {}, done: false }; }
export function useKeys() {}
`;

interface Problem {
  path: string;
  message: string;
}

async function check(course: string, index: number): Promise<{ count: number; problems: Problem[] }> {
  const problems: Problem[] = [];
  // Inside node_modules, so that a built module finds `react` the way any module does.
  const out = resolve("node_modules/.cache/anneal-check", String(index));
  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  writeFileSync(join(out, "package.json"), `{"type":"module"}\n`);
  writeFileSync(join(out, "__anneal.js"), ANNEAL);

  const sources = JSON.parse(library("--mdx", course)) as { path: string; source: string }[];
  const compiled: { path: string; code: string }[] = [];
  for (const { path, source } of sources) {
    try {
      compiled.push({ path, code: String(await compile(source, { jsx: false, development: false })) });
    } catch (reason) {
      problems.push({ path, message: message(reason) });
    }
  }
  writeFileSync(join(out, "__compiled.json"), JSON.stringify(compiled));
  const emitted = JSON.parse(library("--emit", course, join(out, "__compiled.json"), out)) as {
    bodies: string[];
    failures: Problem[];
  };
  problems.push(...emitted.failures);

  for (const path of emitted.bodies) {
    try {
      const module = (await import(pathToFileURL(join(out, `${path}.js`)).href)) as { default?: unknown };
      if (typeof module.default !== "function") throw new Error("it is not something that can be shown");
      const html = renderToString(React.createElement(module.default as React.ComponentType));
      if (!html.trim()) throw new Error("it rendered nothing");
    } catch (reason) {
      problems.push({ path, message: message(reason) });
    }
  }
  return { count: emitted.bodies.length, problems };
}

const courses = process.argv.slice(2);
if (!courses.length) {
  console.error("usage: npm run check:courses -- <course> [course...]");
  process.exit(2);
}
let failed = 0;
for (const [index, course] of courses.entries()) {
  try {
    const { count, problems } = await check(course, index);
    for (const problem of problems) console.log(`error: ${problem.message}\n  --> ${join(course, problem.path)}`);
    failed += problems.length;
    if (!problems.length) console.log(`ok: ${course} (${count} lessons and questions built and rendered)`);
  } catch (reason) {
    failed += 1;
    const stderr = (reason as { stderr?: string }).stderr;
    console.log(`error: ${stderr?.trim() || message(reason)}\n  --> ${course}`);
  }
}
process.exit(failed ? 1 : 0);
