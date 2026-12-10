import { expect, test } from "vitest";
import { compileMdx } from "./mdx";

test("a table, struck-through text, and a bare address are GitHub's Markdown", async () => {
  const code = await compileMdx("| a | b |\n| - | - |\n| 1 | 2 |\n\n~~gone~~ and https://example.com\n");
  expect(code).toContain("table");
  expect(code).toContain("del");
  expect(code).toContain('href: "https://example.com"');
});

test("a link leads to the web or to a place on the card, and not to a file", async () => {
  await compileMdx("[site](https://example.com) [mail](mailto:a@example.com) [up](#top)\n");
  await expect(compileMdx("One.\n\nSee [equality](../02-equality/topic.mdx).\n")).rejects.toThrow(
    /link `..\/02-equality\/topic.mdx` does not lead to a web address/,
  );
  await expect(compileMdx("[paper][1]\n\n[1]: notes.pdf\n")).rejects.toThrow(/notes.pdf/);
});

test("an image is not a link, and the header is stepped over", async () => {
  const code = await compileMdx('+++\ntitle = "T"\n+++\n\n![A scale](scale.svg)\n');
  expect(code).toContain("scale.svg");
  expect(code).not.toContain("title");
});
