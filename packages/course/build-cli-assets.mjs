// Writes the files the `parameter` binary carries into crates/parameter-cli/assets:
// the JavaScript toolkit, bundled with the MDX compiler and React, and the description
// of the `parameter` module that `parameter init` gives a course.
//
//   npm run build:cli-assets
//
// Both are generated, and committed, so that `cargo install` works without Node or npm.
// CI runs this and fails when the committed files differ from what it writes.

import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const here = dirname(fileURLToPath(import.meta.url));
const assets = join(here, "../../crates/parameter-cli/assets");
mkdirSync(assets, { recursive: true });

await build({
  entryPoints: [join(here, "toolkit.ts")],
  outfile: join(assets, "toolkit.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  target: "node20",
  minify: true,
  // The licences of what is bundled, kept at the end of the file.
  legalComments: "eof",
  // React is CommonJS, and asks for Node's own modules with `require`.
  banner: { js: 'import{createRequire as __cr}from"node:module";const require=__cr(import.meta.url);' },
  // React's production build, without the development checks.
  define: { "process.env.NODE_ENV": '"production"' },
  logLevel: "warning",
});
copyFileSync(join(here, "parameter.d.ts"), join(assets, "parameter.d.ts"));
