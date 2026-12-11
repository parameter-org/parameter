//! Compiling a lesson or a prompt: MDX 3 with GitHub's Markdown, as Course
//! format 7 pins it, into a JavaScript module for React's automatic runtime.
//!
//! The compiler is Sätteri's (`satteri-mdxjs`), which reads MDX in Rust with
//! oxc. Parameter adds one rule the dialect does not have: a Markdown link
//! leads to the web, or to a place on the same page, and never to a file.

use satteri_ast::mdast::{DefinitionData, LinkData, MdastNodeType};
use satteri_pulldown_cmark::Options;

/// What a body may hold: GitHub's Markdown, the TOML header between `+++`
/// lines as front matter, and MDX. Nothing else, so maths, YAML front matter,
/// and the rest of the parser's extensions are off.
const DIALECT: Options = Options::ENABLE_GFM
    .union(Options::ENABLE_TABLES)
    .union(Options::ENABLE_FOOTNOTES)
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_TASKLISTS)
    .union(Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS)
    .union(Options::ENABLE_MDX);

/// Compile one MDX file of a course, header and all, to a JavaScript module.
/// A line number in an error is a line of the file.
pub fn compile_mdx(source: &str) -> Result<String, String> {
    check_links(source)?;
    let code = satteri_mdxjs::compile(source, &Default::default(), DIALECT).map_err(|error| error.to_string())?;
    check_names(source, &code)?;
    Ok(code)
}

/// The compiler knows every name a body defines or imports. A component it
/// does not find is looked for in components passed to the body when it is
/// shown, and the compiled body throws if it is not there. A player passes
/// none, so such a body can never be shown: it is an error here, where the
/// author sees it, and not when a learner opens it.
fn check_names(source: &str, code: &str) -> Result<(), String> {
    const MISSING: &str = "_missingMdxReference(\"";
    let Some(at) = code.find(MISSING) else {
        return Ok(());
    };
    let rest = &code[at + MISSING.len()..];
    let name = &rest[..rest.find('"').unwrap_or(rest.len())];
    let line = source
        .lines()
        .position(|text| text.contains(&format!("<{name}")))
        .map(|index| format!(" (line {})", index + 1))
        .unwrap_or_default();
    Err(format!(
        "`<{name}>` is used, and is neither imported nor defined. Import it, such as `import {name} from \"./{name}.tsx\"`{line}"
    ))
}

/// Whether a link leads out of the course: to the web, or to a mail or phone
/// address.
pub fn leads_outside(address: &str) -> bool {
    let lower = address.to_ascii_lowercase();
    ["http://", "https://", "mailto:", "tel:"]
        .iter()
        .any(|scheme| lower.starts_with(scheme))
}

/// A lesson links to the web, or to a place on the same page. A link to a
/// file is an error: what a learner sees next is the player's to decide, and a
/// file a lesson uses is imported, or shown as an image.
fn check_links(source: &str) -> Result<(), String> {
    let (arena, _) = satteri_pulldown_cmark::parse(source, DIALECT);
    for id in 0..arena.len() as u32 {
        let node = arena.get_node(id);
        let url = if node.node_type == MdastNodeType::Link as u8 {
            LinkData::from_bytes(arena.get_type_data(id)).url
        } else if node.node_type == MdastNodeType::Definition as u8 {
            DefinitionData::from_bytes(arena.get_type_data(id)).url
        } else {
            continue;
        };
        let url = arena.get_str(url);
        if !leads_outside(url) && !url.starts_with('#') {
            return Err(format!(
                "link `{url}` does not lead to a web address. A lesson links to the web. It shows an image with `![…](file)`, and imports anything else (line {})",
                node.start_line
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_compiles_for_the_automatic_runtime_and_the_header_is_stepped_over() {
        let code = compile_mdx("+++\ntitle = \"T\"\n+++\n\n| a | b |\n| - | - |\n| 1 | 2 |\n\n~~gone~~\n").unwrap();
        assert!(code.contains("react/jsx-runtime"), "{code}");
        assert!(code.contains("\"table\"") && code.contains("\"del\""), "{code}");
        assert!(!code.contains("title"), "{code}");
    }

    #[test]
    fn a_link_leads_to_the_web_or_a_place_on_the_page() {
        assert!(compile_mdx("[site](https://example.com) [mail](mailto:a@example.com) [up](#top)\n").is_ok());
        let error = compile_mdx("One.\n\nSee [equality](../02-equality/topic.mdx).\n").unwrap_err();
        assert!(
            error.contains("link `../02-equality/topic.mdx`") && error.contains("line 3"),
            "{error}"
        );
        assert!(
            compile_mdx("[paper][1]\n\n[1]: notes.pdf\n")
                .unwrap_err()
                .contains("notes.pdf")
        );
        // An image is not a link.
        assert!(compile_mdx("![A scale](scale.svg)\n").is_ok());
    }

    #[test]
    fn a_component_is_imported_or_defined() {
        let error = compile_mdx("Text.\n\nPress <Tap />.\n").unwrap_err();
        assert!(error.contains("`<Tap>`") && error.contains("line 3"), "{error}");
        assert!(compile_mdx("Press <x.Tap />.\n").unwrap_err().contains("`<x>`"));
        assert!(compile_mdx("import Tap from './Tap.tsx'\n\nPress <Tap />.\n").is_ok());
        assert!(compile_mdx("export function Tap() { return <b>t</b> }\n\nPress <Tap />.\n").is_ok());
        // A lowercase tag is an element, not a component.
        assert!(compile_mdx("<details><summary>More</summary>Text</details>\n").is_ok());
    }

    #[test]
    fn a_comment_is_jsx_and_a_tag_is_closed() {
        assert!(compile_mdx("Text.\n\n<!-- a note -->\n").is_err());
        assert!(compile_mdx("<div>Open\n").is_err());
    }
}
