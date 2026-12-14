//! Compiling a lesson or a prompt: MDX 3 with GitHub's Markdown, as Course
//! format 7 pins it, into a JavaScript module for React's automatic runtime.
//!
//! The compiler is Sätteri's (`satteri-mdxjs`), which reads MDX in Rust with
//! oxc. Parameter adds one rule the dialect does not have: a Markdown link
//! leads to the web, or to a place on the same page, and never to a file.
//! Maths, `$…$` and `$$…$$`, is TeX, and becomes MathML here, with math-core,
//! so a player shows it with the browser's own MathML and no script.

use math_core::{LatexToMathML, MathCoreConfig, MathDisplay};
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
    let code = maths_to_mathml(&code)?;
    images_to_imports(&code)
}

/// The compiler leaves maths as its TeX, in a `<code>` with the class
/// `language-math`, inside a `<pre>` when it is a block of its own:
/// `_jsx(_components.code, { className: "language-math math-inline", children: "x^2" })`.
/// Here each becomes the MathML math-core writes for it, in a `<span>`, or a
/// `<div>` for a block. TeX that math-core cannot read is an error that quotes
/// it, so the author sees it when the course is checked.
fn maths_to_mathml(code: &str) -> Result<String, String> {
    if !code.contains("language-math") {
        return Ok(code.to_string());
    }
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, code, SourceType::mjs()).parse();
    if let Some(problem) = parsed.errors.first() {
        return Err(problem.to_string());
    }
    let mut maths = Maths::default();
    maths.visit_program(&parsed.program);
    let config = MathCoreConfig {
        // The TeX is kept beside the MathML, for a screen reader and for copying.
        annotation: true,
        ..Default::default()
    };
    let converter = LatexToMathML::new(config, Vec::new()).map_err(|error| error.0.to_string())?;
    let mut converted = code.to_string();
    // From the end, so the earlier positions stay where they were.
    for found in maths.found.iter().rev() {
        // `$5 and $10` would be the maths `5 and `. Pandoc's rule is that
        // inline maths has no space just inside its dollars; here such maths
        // is an error, so a price never becomes maths without the author knowing.
        if !found.block && found.tex.trim() != found.tex {
            return Err(format!(
                "`${}$` is read as maths, and maths has no space just inside its dollars. A dollar sign that is not maths is written `\\$`",
                found.tex
            ));
        }
        let display = if found.block {
            MathDisplay::Block
        } else {
            MathDisplay::Inline
        };
        let mathml = converter
            .convert_with_local_state(&found.tex, display)
            .map_err(|error| {
                format!(
                    "the maths `{}` cannot be read: {}",
                    found.tex.trim(),
                    error.error_message()
                )
            })?
            .mathml;
        let (element, class) = if found.block {
            ("div", "math math-display")
        } else {
            ("span", "math math-inline")
        };
        converted.replace_range(
            found.span.start as usize..found.span.end as usize,
            &format!(
                "_jsx({}, {{ className: {}, dangerouslySetInnerHTML: {{ __html: {} }} }})",
                crate::js_string(element),
                crate::js_string(class),
                crate::js_string(&mathml)
            ),
        );
    }
    Ok(converted)
}

/// Each piece of maths in a compiled body: the call that makes it, which for a
/// block is the `<pre>` around it, and its TeX.
#[derive(Default)]
struct Maths {
    found: Vec<FoundMath>,
}

struct FoundMath {
    span: Span,
    tex: String,
    block: bool,
}

impl<'a> Visit<'a> for Maths {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if makes(call, "pre")
            && let Some(inner) = prop(call, "children")
            && let Expression::CallExpression(inner) = inner
            && let Some(tex) = math_tex(inner)
        {
            self.found.push(FoundMath {
                span: call.span,
                tex,
                block: true,
            });
            return;
        }
        if let Some(tex) = math_tex(call) {
            self.found.push(FoundMath {
                span: call.span,
                tex,
                block: false,
            });
            return;
        }
        walk::walk_call_expression(self, call);
    }
}

/// Whether a call makes the body's element `name`: `_jsx(_components.name, …)`.
fn makes(call: &CallExpression<'_>, name: &str) -> bool {
    matches!(
        call.arguments.first(),
        Some(Argument::StaticMemberExpression(member)) if member.property.name == name
            && matches!(&member.object, Expression::Identifier(object) if object.name == "_components")
    )
}

/// The value of a property written in a call's props.
fn prop<'b, 'a>(call: &'b CallExpression<'a>, name: &str) -> Option<&'b Expression<'a>> {
    let Some(Argument::ObjectExpression(props)) = call.arguments.get(1) else {
        return None;
    };
    props.properties.iter().find_map(|property| match property {
        ObjectPropertyKind::ObjectProperty(property)
            if matches!(&property.key, PropertyKey::StaticIdentifier(key) if key.name == name) =>
        {
            Some(&property.value)
        }
        _ => None,
    })
}

/// The TeX of a `<code>` the compiler made for maths.
fn math_tex(call: &CallExpression<'_>) -> Option<String> {
    if !makes(call, "code") {
        return None;
    }
    let Expression::StringLiteral(class) = prop(call, "className")? else {
        return None;
    };
    if !class.value.split(' ').any(|name| name == "language-math") {
        return None;
    }
    match prop(call, "children")? {
        Expression::StringLiteral(tex) => Some(tex.value.to_string()),
        _ => None,
    }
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
    fn maths_is_tex_and_becomes_mathml() {
        let code = compile_mdx("The area is $\\pi r^2$, and\n\n$$\n\\frac{a}{b}\n$$\n").unwrap();
        // Inline maths in a span, a block in a div, each holding MathML with its TeX beside it.
        assert!(
            code.contains("_jsx(\"span\", { className: \"math math-inline\""),
            "{code}"
        );
        assert!(
            code.contains("_jsx(\"div\", { className: \"math math-display\""),
            "{code}"
        );
        assert!(
            code.contains("<math") && code.contains("<mfrac>") && code.contains("application/x-tex"),
            "{code}"
        );
        assert!(
            !code.contains("language-math") && !code.contains("_components.pre"),
            "{code}"
        );
        // Two prices would be maths with a space inside: an error that says how to write a dollar.
        let error = compile_mdx("A price of $5 and $10.\n").unwrap_err();
        assert!(error.contains("`$5 and $`") && error.contains("`\\$`"), "{error}");
        // TeX that cannot be read is an error that quotes it.
        let error = compile_mdx("Broken: $\\frac{1}$\n").unwrap_err();
        assert!(error.contains("the maths `\\frac{1}` cannot be read"), "{error}");
        let error = compile_mdx("Unknown: $\\notacommand x$\n").unwrap_err();
        assert!(error.contains("notacommand"), "{error}");
        // A dollar escaped with a backslash is a dollar.
        let code = compile_mdx("It costs \\$5, or \\$10 with \\$2 off.\n").unwrap();
        assert!(!code.contains("<math"), "{code}");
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
