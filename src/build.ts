// The builder: turns the MDX of a course into scripts the app can show.
//
// A lesson or a prompt is one MDX body. Building it has two steps. MDX is compiled to
// JavaScript, which turns Markdown into calls that make elements and leaves every
// `import` in place. Then esbuild follows those imports through the course, compiles
// each TypeScript or JSX component it reaches, and joins everything into one script.
// The script's default export is a React component.
//
// A link is resolved the ordinary way: a relative path from the file it is written in,
// or `@course/` for the course root. The only bare imports are the two modules the app
// provides. There are no packages, so a course is only its own folder.
//
// Nothing here runs course code, and nothing here depends on the browser or on Tauri.
// The app passes in esbuild and a function that reads a course file, and so does the
// course check that runs in Node.

import { compile } from "@mdx-js/mdx";
import type { BuildOptions, BuildResult, Loader, Plugin } from "esbuild-wasm";

export interface CourseSource {
  /** The file that was read, with its extension, relative to the course. */
  path: string;
  bytes: Uint8Array;
}

/** Reads a course file. A path with no extension is tried as .tsx, .ts, .jsx, then .js. */
export type ReadFile = (path: string) => Promise<CourseSource>;

export interface Bundler {
  build(options: BuildOptions): Promise<BuildResult>;
}

/** One lesson or prompt: the file it is in, and its MDX without the header. */
export interface Body {
  path: string;
  source: string;
}

/** One body, built. `images` maps an image address as written to something an `img` can show. */
export interface Built {
  code: string;
  images: Record<string, string>;
}

/** Modules the app hands to course code. `react/jsx-runtime` is what compiled JSX calls. */
export const APP_MODULES = ["anneal", "react", "react/jsx-runtime"] as const;

const COURSE_ROOT = "@course/";

const MEDIA: Record<string, string> = {
  png: "image/png",
  jpg: "image/jpeg",
  jpeg: "image/jpeg",
  gif: "image/gif",
  webp: "image/webp",
  svg: "image/svg+xml",
  mp3: "audio/mpeg",
  wav: "audio/wav",
  ogg: "audio/ogg",
  m4a: "audio/mp4",
};

const SOURCE: Record<string, Loader> = { tsx: "tsx", ts: "ts", jsx: "jsx", js: "js", json: "json" };

export function extension(path: string): string {
  const name = path.slice(path.lastIndexOf("/") + 1);
  const dot = name.lastIndexOf(".");
  return dot < 0 ? "" : name.slice(dot + 1).toLowerCase();
}

export function isAudio(path: string): boolean {
  return (MEDIA[extension(path)] ?? "").startsWith("audio/");
}

export function directory(path: string): string {
  const slash = path.lastIndexOf("/");
  return slash < 0 ? "" : path.slice(0, slash);
}

/** A course path with `.` and `..` resolved, or null when it would leave the course. */
export function clean(path: string): string | null {
  if (path.startsWith("/") || path.includes("\\")) return null;
  const parts: string[] = [];
  for (const part of path.split("/")) {
    if (part === "" || part === ".") continue;
    if (part === "..") {
      if (!parts.length) return null;
      parts.pop();
    } else if (part.startsWith(".")) return null;
    else parts.push(part);
  }
  return parts.length ? parts.join("/") : null;
}

/** Where a link written in a file in `fromDir` leads. */
export function linkTarget(fromDir: string, link: string): string | null {
  return link.startsWith(COURSE_ROOT) ? clean(link.slice(COURSE_ROOT.length)) : clean(`${fromDir}/${link}`);
}

export function dataUrl(source: CourseSource): string {
  const type = MEDIA[extension(source.path)] ?? "application/octet-stream";
  let binary = "";
  for (let at = 0; at < source.bytes.length; at += 0x8000) {
    binary += String.fromCharCode(...source.bytes.subarray(at, at + 0x8000));
  }
  return `data:${type};base64,${btoa(binary)}`;
}

/** The MDX below a `+++` header. A file with no header is all body. */
export function withoutHeader(text: string): string {
  if (!text.startsWith("+++\n")) return text;
  const close = text.indexOf("\n+++", 3);
  if (close < 0) return text;
  const end = text.indexOf("\n", close + 1);
  return end < 0 ? "" : text.slice(end + 1);
}

/** The local images of a Markdown body: `![alt](address)` where the address is not on the web. */
export function localImages(source: string): string[] {
  const found: string[] = [];
  let fenced = false;
  for (const line of source.split("\n")) {
    const trimmed = line.trimStart();
    if (trimmed.startsWith("```") || trimmed.startsWith("~~~")) {
      fenced = !fenced;
      continue;
    }
    if (fenced) continue;
    for (const match of line.matchAll(/!\[[^\]]*\]\(([^)\s]+)[^)]*\)/g)) {
      const address = match[1];
      if (!address.includes("://") && !address.startsWith("data:")) found.push(address);
    }
  }
  return found;
}

async function compileMdx(source: string): Promise<string> {
  return String(await compile(source, { jsx: false, development: false }));
}

function coursePlugin(read: ReadFile, entryPath: string, source: string): Plugin {
  return {
    name: "course",
    setup(build) {
      build.onResolve({ filter: /.*/ }, (args) => {
        if (args.kind === "entry-point") return { path: entryPath, namespace: "course" };
        if ((APP_MODULES as readonly string[]).includes(args.path)) return { path: args.path, namespace: "app" };
        const relative = args.path.startsWith("./") || args.path.startsWith("../");
        if (!relative && !args.path.startsWith(COURSE_ROOT)) {
          return {
            errors: [
              {
                text: `"${args.path}" is not something a course can import. Import a file by a relative path ("./name", "../name"), from the course root ("@course/components/name"), or one of "anneal" and "react".`,
              },
            ],
          };
        }
        const path = linkTarget(directory(args.importer), args.path);
        if (!path) return { errors: [{ text: `import "${args.path}" does not stay inside the course` }] };
        return { path, namespace: "course" };
      });

      build.onLoad({ filter: /.*/, namespace: "app" }, (args) => ({
        contents: `module.exports = globalThis.__anneal_modules[${JSON.stringify(args.path)}];`,
        loader: "js",
      }));

      build.onLoad({ filter: /.*/, namespace: "course" }, async (args) => {
        if (args.path === entryPath) return { contents: await compileMdx(source), loader: "js" };
        const file = await read(args.path);
        const kind = extension(file.path);
        if (kind in SOURCE) return { contents: file.bytes, loader: SOURCE[kind] };
        // Another MDX file is a snippet: shared prose, used like a component.
        if (kind === "mdx") {
          const text = new TextDecoder().decode(file.bytes);
          return { contents: await compileMdx(withoutHeader(text)), loader: "js" };
        }
        if (kind in MEDIA) return { contents: `module.exports = ${JSON.stringify(dataUrl(file))};`, loader: "js" };
        return { errors: [{ text: `"${file.path}" is not a kind of file a course can import` }] };
      });
    },
  };
}

/** Build one MDX body into a CommonJS script whose default export is the component. */
export async function buildModule(bundler: Bundler, read: ReadFile, entryPath: string, source: string): Promise<string> {
  const result = await bundler.build({
    entryPoints: [entryPath],
    bundle: true,
    write: false,
    format: "cjs",
    platform: "browser",
    target: "es2022",
    jsx: "automatic",
    logLevel: "silent",
    plugins: [coursePlugin(read, entryPath, source)],
  });
  const output = result.outputFiles?.[0];
  if (!output) throw new Error(`${entryPath} produced no output`);
  return output.text;
}

/** The images a body shows, read and ready to display, keyed by the address as written. */
export async function loadImages(read: ReadFile, entryPath: string, source: string): Promise<Record<string, string>> {
  const images: Record<string, string> = {};
  for (const address of new Set(localImages(source))) {
    const path = linkTarget(directory(entryPath), address);
    if (!path) throw new Error(`image "${address}" does not stay inside the course`);
    images[address] = dataUrl(await read(path));
  }
  return images;
}

export interface BuildFailure {
  path: string;
  message: string;
}

/**
 * Build every lesson and prompt of a course. One body that fails does not stop the
 * rest, so an author sees every problem at once.
 */
export async function buildCourse(
  bundler: Bundler,
  read: ReadFile,
  bodies: Body[],
): Promise<{ built: Record<string, Built>; failures: BuildFailure[] }> {
  const built: Record<string, Built> = {};
  const failures: BuildFailure[] = [];
  await Promise.all(
    bodies.map(async ({ path, source }) => {
      try {
        const [code, images] = await Promise.all([buildModule(bundler, read, path, source), loadImages(read, path, source)]);
        built[path] = { code, images };
      } catch (reason) {
        failures.push({ path, message: buildMessage(reason) });
      }
    }),
  );
  failures.sort((left, right) => left.path.localeCompare(right.path));
  return { built, failures };
}

/** Run a built script. `modules` is what `anneal`, `react`, and the JSX runtime resolve to. */
export function evaluate(code: string, modules: Record<string, unknown>): unknown {
  (globalThis as { __anneal_modules?: Record<string, unknown> }).__anneal_modules = modules;
  const module = { exports: {} as { default?: unknown } };
  new Function("module", "exports", code)(module, module.exports);
  return module.exports.default;
}

/** One line a person can act on, from whatever the build threw. */
export function buildMessage(reason: unknown): string {
  const errors = (reason as { errors?: { text: string }[] } | null)?.errors;
  if (errors?.length) return errors.map((item) => item.text).join(" ");
  return reason instanceof Error ? reason.message : String(reason);
}
