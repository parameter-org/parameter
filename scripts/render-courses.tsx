// Builds and renders every lesson and question of a course, outside the app.
//
// `anneal-validate` reads the headers and checks that every link leads to a file. It
// does not read MDX or TypeScript. This does: it runs the build the app runs when it
// opens a course, then renders each result once, so a syntax error or a component that
// throws is found here and not in front of a learner.
//
//   npm run check:courses -- examples/intervals

import * as esbuild from "esbuild-wasm";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import * as React from "react";
import * as jsxRuntime from "react/jsx-runtime";
import { renderToString } from "react-dom/server";
import { AttemptContext, courseModule } from "../src/anneal";
import { buildCourse, buildMessage, evaluate, type Body, type ReadFile } from "../src/build";

const MODULES = { anneal: courseModule, react: React, "react/jsx-runtime": jsxRuntime };
const EXTENSIONS = ["tsx", "ts", "jsx", "js"];

function reader(root: string): ReadFile {
  return async (path) => {
    const found = [path, ...EXTENSIONS.map((extension) => `${path}.${extension}`)].find((candidate) => {
      const full = join(root, candidate);
      return existsSync(full) && statSync(full).isFile();
    });
    if (!found) throw new Error(`"${path}" is not in the course`);
    return { path: found, bytes: new Uint8Array(readFileSync(join(root, found))) };
  };
}

// The library decides what a topic and a question are, and splits each header from its
// body. Asking it keeps one set of rules.
function bodies(root: string): Body[] {
  const out = execFileSync("cargo", ["run", "-q", "-p", "anneal-core", "--bin", "anneal-validate", "--", "--bodies", root], {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "pipe"],
  });
  return JSON.parse(out) as Body[];
}

const courses = process.argv.slice(2);
if (!courses.length) {
  console.error("usage: npm run check:courses -- <course> [course...]");
  process.exit(2);
}
let failed = 0;
for (const root of courses) {
  const problems: { path: string; message: string }[] = [];
  let count = 0;
  try {
    const found = bodies(root);
    count = found.length;
    const { built, failures } = await buildCourse(esbuild, reader(root), found);
    problems.push(...failures);
    for (const [path, { code, images }] of Object.entries(built)) {
      try {
        const Shown = evaluate(code, MODULES) as React.ComponentType<{ components?: object }>;
        if (typeof Shown !== "function") throw new Error("did not build into something that can be shown");
        const img = ({ src, alt }: { src?: string; alt?: string }) => <img src={images[src ?? ""] ?? src} alt={alt ?? ""} />;
        const html = renderToString(
          <AttemptContext.Provider value={{ submit() {}, done: false }}>
            <Shown components={{ img }} />
          </AttemptContext.Provider>,
        );
        if (!html.trim()) throw new Error("rendered nothing");
      } catch (reason) {
        problems.push({ path, message: buildMessage(reason) });
      }
    }
  } catch (reason) {
    const stderr = (reason as { stderr?: string }).stderr;
    problems.push({ path: "", message: stderr?.trim() || buildMessage(reason) });
  }
  for (const problem of problems) console.log(`error: ${problem.message}\n  --> ${join(root, problem.path)}`);
  if (problems.length) failed += problems.length;
  else console.log(`ok: ${root} (${count} lessons and questions built and rendered)`);
}
await esbuild.stop();
process.exit(failed ? 1 : 0);
