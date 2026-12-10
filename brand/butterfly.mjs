// Parameter's mark: a butterfly drawn by one smooth, closed parametric curve,
//
//   r(t) = e^(sin t) − 2 cos 4t + 2,   x = r cos t,   y = r sin t,   0 ≤ t < 2π.
//
// It is Temple Fay's butterfly curve, e^(sin t) − 2 cos 4t, lifted by 2. Fay's
// r goes below zero, where the curve passes through the centre and draws
// small loops on the far side. Lifted, r stays above zero, so the curve never
// crosses itself: two large upper wings, two smaller lower ones, a notch
// between the upper wings, and a waist.
//
// Every logo and favicon is written from the curve by this script, so none of
// them is edited by hand.
//
//   node brand/butterfly.mjs
//
// It writes the SVGs, then the PNG and ICO fallbacks with `rsvg-convert`
// (librsvg) when it is installed.

import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

// The palette, from src/tokens.css.
const INK = "#1a1a18";
const PAPER = "#f4f3ef";
const NIGHT_INK = "#ecebe6";

const r = (t) => Math.exp(Math.sin(t)) - 2 * Math.cos(4 * t) + 2;

// Sampled finely enough to be smooth at any size. SVG's y points down, so the
// large wings, where sin t is large, go up.
const SAMPLES = 900;
const raw = [];
for (let i = 0; i < SAMPLES; i++) {
  const t = (2 * Math.PI * i) / SAMPLES;
  raw.push([r(t) * Math.cos(t), -r(t) * Math.sin(t)]);
}

// Scaled so the butterfly spans 100 units at its widest, centred.
const xs = raw.map(([x]) => x);
const ys = raw.map(([, y]) => y);
const scale = 100 / Math.max(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys));
const midX = (Math.max(...xs) + Math.min(...xs)) / 2;
const midY = (Math.max(...ys) + Math.min(...ys)) / 2;
const n = (value) => (Math.round(value * 10) / 10).toString();
const PATH = `M${raw.map(([x, y]) => `${n((x - midX) * scale)} ${n((y - midY) * scale)}`).join("L")}Z`;

/** A square SVG of the curve, with `margin` units of room on every side. */
function mark({ margin, body, style = "", title = "Parameter" }) {
  const half = 50 + margin;
  const box = `${-half} ${-half} ${2 * half} ${2 * half}`;
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${box}" role="img" aria-label="${title}">
${style ? `<style>${style}</style>\n` : ""}${body}
</svg>
`;
}

const stroked = (color, width) =>
  `<path d="${PATH}" fill="none" stroke="${color}" stroke-width="${width}" stroke-linejoin="round"/>`;
const filled = (color) => `<path d="${PATH}" fill="${color}"/>`;

const files = {
  // The mark, a drawn line, for anywhere it is shown at 48 pixels or more.
  "brand/logo.svg": mark({ margin: 4, body: stroked(INK, 2.4) }),
  "brand/logo-night.svg": mark({ margin: 4, body: stroked(NIGHT_INK, 2.4) }),
  // The solid silhouette, for small sizes, where a line is too thin to read.
  "brand/logo-solid.svg": mark({ margin: 2, body: filled(INK) }),
  // The docs' header: the line, a little heavier, beside the serif title.
  "docs/src/assets/logo-light.svg": mark({ margin: 4, body: stroked(INK, 4.5) }),
  "docs/src/assets/logo-dark.svg": mark({ margin: 4, body: stroked(NIGHT_INK, 4.5) }),
  // The favicon: the silhouette in ink, or in night ink on a dark browser.
  "docs/public/favicon.svg": mark({
    margin: 2,
    style: `path{fill:${INK}}@media (prefers-color-scheme:dark){path{fill:${NIGHT_INK}}}`,
    body: `<path d="${PATH}"/>`,
  }),
  // For a home screen, which fills a transparent icon with black: the
  // silhouette on a square of paper.
  "brand/icon-square.svg": `<svg xmlns="http://www.w3.org/2000/svg" viewBox="-70 -70 140 140" role="img" aria-label="Parameter">
<rect x="-70" y="-70" width="140" height="140" fill="${PAPER}"/>
${filled(INK)}
</svg>
`,
  // Profile pictures, which are usually cropped to a circle: the silhouette
  // with room enough that the circle never touches a wing.
  "brand/avatar-light.svg": `<svg xmlns="http://www.w3.org/2000/svg" viewBox="-78 -78 156 156" role="img" aria-label="Parameter">
<rect x="-78" y="-78" width="156" height="156" fill="${PAPER}"/>
${filled(INK)}
</svg>
`,
  "brand/avatar-dark.svg": `<svg xmlns="http://www.w3.org/2000/svg" viewBox="-78 -78 156 156" role="img" aria-label="Parameter">
<rect x="-78" y="-78" width="156" height="156" fill="${INK}"/>
${filled(NIGHT_INK)}
</svg>
`,
};

for (const [path, text] of Object.entries(files)) {
  mkdirSync(dirname(join(root, path)), { recursive: true });
  writeFileSync(join(root, path), text);
  console.log(`wrote ${path}`);
}

// The fallbacks need a rasteriser.
function png(svg, size, out) {
  execFileSync("rsvg-convert", ["-w", String(size), "-h", String(size), join(root, svg), "-o", out]);
}
try {
  execFileSync("rsvg-convert", ["--version"], { stdio: "ignore" });
} catch {
  console.log("rsvg-convert is not installed, so the PNG and ICO files were not written");
  process.exit(0);
}
png("brand/icon-square.svg", 180, join(root, "docs/public/apple-touch-icon.png"));
console.log("wrote docs/public/apple-touch-icon.png");
png("brand/icon-square.svg", 1024, join(root, "brand/icon-1024.png"));
console.log("wrote brand/icon-1024.png");
for (const scheme of ["light", "dark"]) {
  png(`brand/avatar-${scheme}.svg`, 1024, join(root, `brand/avatar-${scheme}.png`));
  console.log(`wrote brand/avatar-${scheme}.png`);
}

// favicon.ico: 16, 32, and 48 pixel PNGs of the silhouette, in one ICO file,
// which may hold PNG images as they are.
const sizes = [16, 32, 48];
const images = sizes.map((size) => {
  const out = join(root, `brand/.favicon-${size}.png`);
  png("brand/logo-solid.svg", size, out);
  const data = readFileSync(out);
  execFileSync("rm", [out]);
  return data;
});
const header = Buffer.alloc(6 + 16 * sizes.length);
header.writeUInt16LE(0, 0);
header.writeUInt16LE(1, 2);
header.writeUInt16LE(sizes.length, 4);
let offset = header.length;
sizes.forEach((size, i) => {
  const entry = 6 + 16 * i;
  header.writeUInt8(size, entry);
  header.writeUInt8(size, entry + 1);
  header.writeUInt16LE(1, entry + 4);
  header.writeUInt16LE(32, entry + 6);
  header.writeUInt32LE(images[i].length, entry + 8);
  header.writeUInt32LE(offset, entry + 12);
  offset += images[i].length;
});
writeFileSync(join(root, "docs/public/favicon.ico"), Buffer.concat([header, ...images]));
console.log("wrote docs/public/favicon.ico");
