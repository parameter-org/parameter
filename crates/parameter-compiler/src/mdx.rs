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
use parameter_course::{ELEMENTS, Mdx};

/// Compile one MDX file of a course, header and all, to a JavaScript module.
/// A line number in an error is a line of the file.
pub fn compile_mdx(source: &str) -> Result<String, String> {
    // The file is parsed once: the checks read the tree, and the same tree is
    // compiled, as `satteri_mdxjs::compile` would compile the text.
    let mdx = Mdx::parse(source);
    if let Some(problem) = mdx.syntax_errors().into_iter().next() {
        return Err(format!("{} (line {})", problem.name, problem.line));
    }
    check_links(&mdx)?;
    check_names(&mdx)?;
    let mut hast = satteri_ast::hast::mdast_arena_to_hast_arena_with_options(mdx.arena(), &Default::default());
    // The conversion does not carry over that the tree is MDX.
    hast.mdx = true;
    let code = satteri_mdxjs::compile_hast_arena(&hast, &Default::default()).map_err(|error| error.to_string())?;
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
            let specifier = if path.starts_with("./")
                || path.starts_with("../")
                || path.starts_with(parameter_course::COURSE_PREFIX)
            {
                path.to_string()
            } else {
                format!("./{path}")
            };
            format!("import _parameterImage{index} from {};\n", crate::js_string(&specifier))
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

/// A component a body neither imports nor defines would be looked for in
/// components passed to the body when it is shown, and the compiled body
/// throws if it is not there. A player passes none, so such a body can never
/// be shown: it is an error here, where the author sees it, and not when a
/// learner opens it. The question elements are no different: a question
/// imports them from `parameter`.
fn check_names(mdx: &Mdx) -> Result<(), String> {
    let Some(missing) = mdx.undefined_components().into_iter().next() else {
        return Ok(());
    };
    let name = missing.name.as_str();
    let import = if ELEMENTS.contains(&name) {
        let used: Vec<&str> = ELEMENTS
            .iter()
            .copied()
            .filter(|element| mdx.components().iter().any(|found| found.name == *element))
            .collect();
        format!(
            "It is the player's: `import {{ {} }} from \"parameter\"`",
            used.join(", ")
        )
    } else {
        format!("Import it, such as `import {name} from \"./{name}.tsx\"`")
    };
    Err(format!(
        "`<{name}>` is used, and is neither imported nor defined. {import} (line {})",
        missing.line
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
fn check_links(mdx: &Mdx) -> Result<(), String> {
    for link in mdx.links() {
        if !leads_outside(&link.name) && !link.name.starts_with('#') {
            return Err(format!(
                "link `{}` does not lead to a web address. A lesson links to the web. It shows an image with `![…](file)`, and imports anything else (line {})",
                link.name, link.line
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
        let code = compile_mdx("![A scale](scale.svg)\n\n![Again](./scale.svg) ![Shared](@/media/a.png)\n\n![Web](https://example.com/a.png)\n").unwrap();
        assert!(code.contains("import _parameterImage0 from \"./scale.svg\";"), "{code}");
        assert!(
            code.contains("import _parameterImage2 from \"@/media/a.png\";"),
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
