// The JavaScript half of the `parameter` command: rendering what the builder built, which
// is the one step that needs JavaScript. The builder, in Rust, compiles every lesson,
// prompt, and component. This is bundled into one file with React, and the binary carries
// that file, so an author needs Node and nothing from npm.
//
//   node toolkit.mjs render <out>    stdin: [path]    stdout: { failures, html }
//
// `render` imports each lesson and prompt built into <out> and renders it once, the way a
// learner would see it, so a component that throws is found before anyone studies the
// course. `html` is what each one rendered to, which the rendering cases compare.

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
import * as React from "react";
import * as jsxRuntime from "react/jsx-runtime";
import { renderToStaticMarkup } from "react-dom/server";

interface Failure {
  path: string;
  message: string;
}

function message(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason);
}

// What a course gets for `parameter` here: a question that has not been answered, and a
// keyboard nobody is pressing. It is checked against the description a course is given.
const parameter: typeof import("parameter") = {
  useAttempt: () => ({ submit() {}, done: false }),
  useKeys() {},
};

// The folder the command tells the compiler to import these from, inside <out>.
const APP_FOLDER = "__app";
const provided: Record<string, Record<string, unknown>> = {
  react: React as unknown as Record<string, unknown>,
  "react/jsx-runtime": jsxRuntime as unknown as Record<string, unknown>,
  parameter: parameter as unknown as Record<string, unknown>,
};

// Each module the app provides becomes a file in <out>/__app that hands on this
// process's own copy, so a course and the renderer share one React.
function writeAppModules(out: string) {
  (globalThis as { __parameter_modules?: unknown }).__parameter_modules = provided;
  for (const [name, exports] of Object.entries(provided)) {
    const names = Object.keys(exports).filter((key) => key !== "default" && /^[A-Za-z_$][\w$]*$/.test(key));
    const code = `const provided = globalThis.__parameter_modules[${JSON.stringify(name)}];\nexport default provided;\nexport const { ${names.join(", ")} } = provided;\n`;
    const file = join(out, APP_FOLDER, `${name}.js`);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, code);
  }
  writeFileSync(join(out, "package.json"), `{"type":"module"}\n`);
}

async function render(out: string, bodies: string[]) {
  writeAppModules(out);
  const failures: Failure[] = [];
  const html: Record<string, string> = {};
  for (const path of bodies) {
    let module: { default?: unknown };
    try {
      module = (await import(pathToFileURL(join(out, `${path}.js`)).href)) as { default?: unknown };
    } catch (reason) {
      failures.push({ path, message: `it could not be loaded: ${message(reason)}` });
      continue;
    }
    if (typeof module.default !== "function") {
      failures.push({ path, message: "it is not something that can be shown" });
      continue;
    }
    try {
      const rendered = renderToStaticMarkup(React.createElement(module.default as React.ComponentType));
      if (!rendered.trim()) failures.push({ path, message: "it rendered nothing" });
      html[path] = rendered;
    } catch (reason) {
      failures.push({ path, message: `it threw while rendering: ${message(reason)}` });
    }
  }
  return { failures, html };
}

const [command, out] = process.argv.slice(2);
const input = JSON.parse(readFileSync(0, "utf8"));
let result: unknown;
if (command === "render" && out) result = await render(out, input);
else {
  process.stderr.write("usage: toolkit.mjs render <out>\n");
  process.exit(2);
}
process.stdout.write(JSON.stringify(result));
