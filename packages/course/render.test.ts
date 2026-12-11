// The conformance cases in `conformance/render`: a body, compiled the way the course
// format pins it and rendered with nothing given to it, is the HTML its case says, or the
// error it says. `PARAMETER_BLESS=1 npm test` writes each case's expected HTML; read what
// it wrote against the specification before committing it.

import { mkdtempSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { type ComponentType, createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import { compileMdx } from "./mdx";

interface Case {
  about: string;
  body: string;
  html?: string;
  error?: "compile" | "render";
}

const folder = fileURLToPath(new URL("../../conformance/render/", import.meta.url));
const runtime = pathToFileURL(createRequire(import.meta.url).resolve("react/jsx-runtime")).href;
const scratch = mkdtempSync(join(tmpdir(), "parameter-render-"));
const bless = process.env.PARAMETER_BLESS === "1";

/**
 * HTML as the cases compare it. A renderer may add hints of its own, as React adds a
 * preload for each image, and may break lines between elements: neither is the body's.
 * Spaces inside a line are kept, since a space between two words in different elements
 * is text.
 */
function comparable(html: string): string {
  return html
    .replace(/<link rel="preload"[^>]*\/>/g, "")
    .replace(/>\s*\n\s*</g, "><")
    .trim();
}

/** Compile a body as the course format says, and load it as a module. */
async function load(source: string, name: string): Promise<ComponentType> {
  const code = await compileMdx(source);
  const file = join(scratch, `${name}.mjs`);
  writeFileSync(file, code.replaceAll('"react/jsx-runtime"', JSON.stringify(runtime)));
  const module = (await import(pathToFileURL(file).href)) as { default: ComponentType };
  return module.default;
}

for (const name of readdirSync(folder, { withFileTypes: true })
  .filter((entry) => entry.isDirectory())
  .map((entry) => entry.name)
  .sort()) {
  const dir = join(folder, name);
  const spec = JSON.parse(readFileSync(join(dir, "case.json"), "utf8")) as Case;
  const source = readFileSync(join(dir, spec.body), "utf8");
  test(`render: ${name}: ${spec.about}`, async () => {
    if (spec.error === "compile") {
      await expect(compileMdx(source)).rejects.toThrow();
      return;
    }
    const Body = await load(source, name);
    if (spec.error === "render") {
      expect(() => renderToStaticMarkup(createElement(Body))).toThrow();
      return;
    }
    const html = renderToStaticMarkup(createElement(Body));
    const expected = join(dir, spec.html ?? "expected.html");
    if (bless) {
      writeFileSync(expected, `${html.replace(/<link rel="preload"[^>]*\/>/g, "")}\n`);
      return;
    }
    expect(comparable(html)).toBe(comparable(readFileSync(expected, "utf8")));
  });
}
