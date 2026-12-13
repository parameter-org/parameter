//! Compiling a lesson or a prompt: MDX 3 with GitHub's Markdown, as Course
//! format 7 pins it, into a JavaScript module for React's automatic runtime.
//!
//! The compiler is Sätteri's (`satteri-mdxjs`), which reads MDX in Rust with
//! oxc. Parameter adds one rule the dialect does not have: a Markdown link
//! leads to the web, or to a place on the same page, and never to a file.

use oxc::allocator::Allocator;
use oxc::ast::ast::{Argument, CallExpression, Expression, ObjectPropertyKind, PropertyKey};
use oxc::ast_visit::{Visit, walk};
use oxc::parser::Parser;
use oxc::span::{SourceType, Span};
use parameter_course::{DIALECT, ELEMENTS};
use satteri_ast::mdast::{DefinitionData, LinkData, MdastNodeType};

/// Compile one MDX file of a course, header and all, to a JavaScript module.
/// A line number in an error is a line of the file.
pub fn compile_mdx(source: &str) -> Result<String, String> {
    check_links(source)?;
    let code = satteri_mdxjs::compile(source, &Default::default(), DIALECT).map_err(|error| error.to_string())?;
    check_names(source, &code)?;
    images_to_imports(&code)
}

/// A Markdown image names a file of the course, from the file it is written
/// in, as `![A scale](scale.svg)`. The compiler leaves that path as a string,
/// which a page could not load. Here each one becomes an import of the file,
/// so the builder links it as it links any media a component imports, and a
/// player gives it an address like any other: a player never resolves a path.
fn images_to_imports(code: &str) -> Result<String, String> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, code, SourceType::mjs()).parse();
    if let Some(problem) = parsed.errors.first() {
        return Err(problem.to_string());
    }
    let mut images = Images::default();
    images.visit_program(&parsed.program);
    if images.found.is_empty() {
        return Ok(code.to_string());
    }
    let mut names: Vec<&str> = Vec::new();
    let mut linked = code.to_string();
    for (_, path) in &images.found {
        if !names.contains(&path.as_str()) {
            names.push(path);
        }
    }
    // From the end, so the earlier positions stay where they were.
    for (span, path) in images.found.iter().rev() {
        let index = names.iter().position(|name| name == path).unwrap_or(0);
        linked.replace_range(
            span.start as usize..span.end as usize,
            &format!("_parameterImage{index}"),
        );
    }
    let imports: String = names
        .iter()
        .enumerate()
        .map(|(index, path)| {
            let specifier = if path.starts_with("./") || path.starts_with("../") || path.starts_with("@course/") {
                path.to_string()
            } else {
                format!("./{path}")
            };
            format!("import _parameterImage{index} from {specifier:?};\n")
        })
        .collect();
    Ok(imports + &linked)
}

/// Every `src` written as a string in a call that makes an image of the body:
/// `_jsx(_components.img, { src: "scale.svg", alt: "A scale" })`.
#[derive(Default)]
struct Images {
    found: Vec<(Span, String)>,
}

impl<'a> Visit<'a> for Images {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        let makes_image = matches!(
            call.arguments.first(),
            Some(Argument::StaticMemberExpression(member)) if member.property.name == "img"
                && matches!(&member.object, Expression::Identifier(object) if object.name == "_components")
        );
        if makes_image && let Some(Argument::ObjectExpression(props)) = call.arguments.get(1) {
            for property in &props.properties {
                if let ObjectPropertyKind::ObjectProperty(property) = property
                    && matches!(&property.key, PropertyKey::StaticIdentifier(key) if key.name == "src")
                    && let Expression::StringLiteral(value) = &property.value
                    && is_course_path(&value.value)
                {
                    self.found.push((value.span, value.value.to_string()));
                }
            }
        }
        walk::walk_call_expression(self, call);
    }
}

/// Whether an image's address is a file of the course, and not on the web.
fn is_course_path(address: &str) -> bool {
    !address.is_empty() && !address.contains("://") && !address.starts_with("data:") && !address.starts_with("//")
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
    let line = parameter_course::components(source)
        .into_iter()
        .find(|element| element.name == name)
        .map(|element| format!(" (line {})", element.line))
        .unwrap_or_default();
    let import = if ELEMENTS.contains(&name) {
        let used: Vec<&str> = ELEMENTS
            .iter()
            .copied()
            .filter(|element| {
                parameter_course::components(source)
                    .iter()
                    .any(|found| found.name == *element)
            })
            .collect();
        format!(
            "It is the player's: `import {{ {} }} from \"parameter\"`",
            used.join(", ")
        )
    } else {
        format!("Import it, such as `import {name} from \"./{name}.tsx\"`")
    };
    Err(format!(
        "`<{name}>` is used, and is neither imported nor defined. {import}{line}"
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
    fn an_image_of_the_course_is_imported() {
        let code = compile_mdx("![A scale](scale.svg)\n\n![Again](./scale.svg) ![Shared](@course/media/a.png)\n\n![Web](https://example.com/a.png)\n").unwrap();
        assert!(code.contains("import _parameterImage0 from \"./scale.svg\";"), "{code}");
        assert!(
            code.contains("import _parameterImage2 from \"@course/media/a.png\";"),
            "{code}"
        );
        assert!(code.contains("src: _parameterImage0"), "{code}");
        assert!(code.contains("\"https://example.com/a.png\""), "{code}");
        // The same file written two ways is two imports of one module, which the builder links once.
        assert!(code.contains("import _parameterImage1 from \"./scale.svg\";"), "{code}");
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
    fn the_players_elements_are_imported_like_any_component() {
        let choice = "import { Choice, Option, Input } from 'parameter'\n\nWhich?\n\n<Choice>\n  <Option>a</Option>\n  <Option correct>b</Option>\n</Choice>\n\nOr <Input answer=\"b\" />.\n";
        let code = compile_mdx(choice).unwrap();
        assert!(
            code.contains("from 'parameter'") || code.contains("from \"parameter\""),
            "{code}"
        );
        let error = compile_mdx("Which?\n\n<Choice>\n  <Option>a</Option>\n</Choice>\n").unwrap_err();
        assert!(
            error.contains("import { Choice, Option } from \"parameter\"") && error.contains("line 3"),
            "{error}"
        );
    }

    #[test]
    fn a_comment_is_jsx_and_a_tag_is_closed() {
        assert!(compile_mdx("Text.\n\n<!-- a note -->\n").is_err());
        assert!(compile_mdx("<div>Open\n").is_err());
    }
}
