// The one place MDX is compiled, for the app and for `npm run check:courses`. It belongs to
// the course side: it says what a body may hold. The app imports it and never the reverse.

import { compile } from "@mdx-js/mdx";
import remarkFrontmatter from "remark-frontmatter";
import remarkGfm from "remark-gfm";

interface Node {
  type: string;
  url?: string;
  children?: Node[];
}

/**
 * A link in a lesson leads to the web, or to a place on the same card. A lesson cannot
 * link to another lesson, because the app decides what is shown next, so a link to a
 * file is an error. A file a lesson uses is imported, or shown as an image.
 */
function onlyOutsideLinks() {
  return (tree: Node, file: { fail(reason: string, place?: Node): never }) => {
    const visit = (node: Node) => {
      if ((node.type === "link" || node.type === "definition") && node.url !== undefined) {
        if (!leadsOutside(node.url) && !node.url.startsWith("#")) {
          file.fail(
            `link \`${node.url}\` does not lead to a web address. A lesson links to the web. It shows an image with \`![…](file)\`, and imports anything else`,
            node,
          );
        }
      }
      node.children?.forEach(visit);
    };
    visit(tree);
  };
}

/**
 * Whether a link leads out of the app: to the web, or to a mail or phone address.
 * A course may link to these, and to a place on the same card, `#name`.
 */
export function leadsOutside(address: string): boolean {
  return /^(https?:\/\/|mailto:|tel:)/i.test(address);
}

/**
 * Compile one MDX file of a course to a JavaScript module. The file is compiled whole.
 * Its TOML header, between two `+++` lines, is frontmatter that the compiler steps over,
 * so a line number in an error is a line of the file. Markdown is GitHub's: tables,
 * struck-through text, task lists, footnotes, and a bare address as a link.
 */
export async function compileMdx(source: string): Promise<string> {
  const compiled = await compile(source, {
    jsx: false,
    development: false,
    remarkPlugins: [[remarkFrontmatter, ["toml"]], remarkGfm, onlyOutsideLinks],
  });
  return String(compiled);
}
