// The one place MDX is compiled, for the app and for `npm run check:courses`.

import { compile } from "@mdx-js/mdx";
import remarkFrontmatter from "remark-frontmatter";

/**
 * Compile one MDX file of a course to a JavaScript module. The file is compiled whole.
 * Its TOML header, between two `+++` lines, is frontmatter that the compiler steps over,
 * so a line number in an error is a line of the file.
 */
export async function compileMdx(source: string): Promise<string> {
  const compiled = await compile(source, {
    jsx: false,
    development: false,
    remarkPlugins: [[remarkFrontmatter, ["toml"]]],
  });
  return String(compiled);
}
