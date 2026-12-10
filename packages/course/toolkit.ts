// The JavaScript half of the `parameter` command. The command runs it with Node, for the
// two steps that need JavaScript: compiling MDX, and rendering what was built. It is
// bundled into one file, with the MDX compiler and React, and the binary carries that
// file, so an author needs Node and nothing from npm.
//
//   node toolkit.mjs compile         stdin: [{ path, source }]   stdout: { compiled, failures }
//   node toolkit.mjs render <out>    stdin: [path]               stdout: { failures }
//
// `compile` uses the same MDX setup as the app, from ./mdx. `render` imports each lesson
// and prompt the command built into <out> and renders it once, the way a learner would
// see it, so a component that throws is found before anyone studies the course.

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
import * as React from "react";
import * as jsxRuntime from "react/jsx-runtime";
import { renderToString } from "react-dom/server";
import { compileMdx } from "./mdx";

interface Failure {
  path: string;
  message: string;
}

// The MDX compiler says where in the file a problem is. The file is compiled whole, so
// that is a line of the file the author has open.
function message(reason: unknown): string {
  const text = reason instanceof Error ? reason.message : String(reason);
  const { line, column } = (reason ?? {}) as { line?: number; column?: number };
  return typeof line === "number"
    ? `${text} (line ${line}${typeof column === "number" ? `, column ${column}` : ""})`
    : text;
}

// What a course gets for `parameter` here: a question that has not been answered, and a
// keyboard nobody is pressing. It is checked against the description a course is given.
const parameter: typeof import("parameter") = {
  Rating: { Again: 1, Hard: 2, Good: 3, Easy: 4 },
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

async function compile(sources: { path: string; source: string }[]) {
  const compiled: { path: string; code: string }[] = [];
  const failures: Failure[] = [];
  for (const { path, source } of sources) {
    try {
      compiled.push({ path, code: await compileMdx(source) });
    } catch (reason) {
      failures.push({ path, message: message(reason) });
    }
  }
  return { compiled, failures };
}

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
      const html = renderToString(React.createElement(module.default as React.ComponentType));
      if (!html.trim()) failures.push({ path, message: "it rendered nothing" });
    } catch (reason) {
      failures.push({ path, message: `it threw while rendering: ${message(reason)}` });
    }
  }
  return { failures };
}

const [command, out] = process.argv.slice(2);
const input = JSON.parse(readFileSync(0, "utf8"));
let result: unknown;
if (command === "compile") result = await compile(input);
else if (command === "render" && out) result = await render(out, input);
else {
  process.stderr.write("usage: toolkit.mjs compile | render <out>\n");
  process.exit(2);
}
process.stdout.write(JSON.stringify(result));
