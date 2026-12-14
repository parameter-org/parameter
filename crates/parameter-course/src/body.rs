//! What a question's body says about how it is answered: the course format,
//! section 4, "Answering a question".
//!
//! A question is answered with one of the player's elements, which it imports
//! from `parameter` and writes in its body: `<Choice>` and its `<Option>`s, or
//! `<Input>`. Their attributes are literals, so the answer is read here from
//! the body's syntax tree, with nothing run. A question with none of them is
//! answered by a component of the course's own.

use oxc::allocator::Allocator;
use oxc::ast::ast::{ArrayExpressionElement, Expression};
use oxc::parser::Parser;
use oxc::span::SourceType;
use satteri_arena::{Arena, Mdast};
use satteri_ast::mdast::{MdastNodeType, text_content};

use crate::mdx::{Mdx, Value};
use crate::parse::Check;

/// How the question in `mdx`, the whole file, is answered, and every
/// problem with how it is written. `id` is the question's name.
pub fn read_check(id: &str, mdx: &Mdx) -> (Option<Check>, Vec<String>) {
    let arena = mdx.arena();
    let mut problems = Vec::new();
    let mut asked: Vec<(u32, &str)> = Vec::new();
    for node in mdx.nodes() {
        let Some(name) = mdx.question_element(node) else {
            continue;
        };
        let line = mdx.line(node);
        match name {
            "Choice" | "Input" => asked.push((node, name)),
            "Option" if mdx.parent(node).and_then(|parent| mdx.question_element(parent)) != Some("Choice") => {
                problems.push(format!(
                    "question `{id}` has an `<Option>` outside a `<Choice>` (line {line})"
                ));
            }
            _ => {}
        }
    }
    let Some(&(node, name)) = asked.first() else {
        return (Some(Check::Custom), problems);
    };
    if asked.len() > 1 {
        let line = arena.get_node(asked[1].0).start_line;
        problems.push(format!(
            "question `{id}` is answered more than once: it has a `<{name}>` and a `<{}>`. A question has one `<Choice>` or `<Input>` (line {line})",
            asked[1].1
        ));
        return (None, problems);
    }
    let line = arena.get_node(node).start_line;
    let check = match name {
        "Choice" => choice(id, mdx, node, line, &mut problems),
        _ => input(id, mdx, node, line, &mut problems),
    };
    (check, problems)
}

fn no_attributes(id: &str, mdx: &Mdx, node: u32, name: &str, line: u32, problems: &mut Vec<String>) {
    for (attribute, _) in mdx.attributes(node) {
        problems.push(format!(
            "question `{id}` gives `<{name}>` `{attribute}`, which it does not take (line {line})"
        ));
    }
}

fn choice(id: &str, mdx: &Mdx, node: u32, line: u32, problems: &mut Vec<String>) -> Option<Check> {
    let arena = mdx.arena();
    no_attributes(id, mdx, node, "Choice", line, problems);
    let mut options = Vec::new();
    let mut correct = Vec::new();
    for &child in arena.get_children(node) {
        let child_line = arena.get_node(child).start_line;
        if mdx.question_element(child) != Some("Option") {
            if !text_content(arena, child).trim().is_empty() || mdx.element_name(child).is_some() {
                problems.push(format!(
                    "question `{id}` has something other than an `<Option>` in its `<Choice>` (line {child_line})"
                ));
            }
            continue;
        }
        for (attribute, value) in mdx.attributes(child) {
            match (attribute, value) {
                ("correct", Value::Bare) => correct.push(options.len()),
                ("correct", _) => problems.push(format!(
                    "question `{id}` gives `correct` a value. Write it alone: `<Option correct>` (line {child_line})"
                )),
                (other, _) => problems.push(format!(
                    "question `{id}` gives `<Option>` `{other}`, which it does not take (line {child_line})"
                )),
            }
        }
        let text = plain_text(arena, child);
        if text.is_empty() && arena.get_children(child).is_empty() {
            problems.push(format!("question `{id}` has an empty `<Option>` (line {child_line})"));
        } else if !text.is_empty() && options.contains(&text) {
            problems.push(format!(
                "question `{id}` has the option `{text}` twice (line {child_line})"
            ));
        }
        // An option that is only a component, or an image with no
        // description, is named by its place.
        options.push(if text.is_empty() {
            format!("option {}", options.len() + 1)
        } else {
            text
        });
    }
    if options.len() < 2 {
        problems.push(format!(
            "question `{id}` has a `<Choice>` with fewer than two `<Option>`s (line {line})"
        ));
        return None;
    }
    match correct.as_slice() {
        [one] => Some(Check::Choice { options, correct: *one }),
        [] => {
            problems.push(format!(
                "question `{id}` has no `<Option correct>`: mark the right option (line {line})"
            ));
            None
        }
        _ => {
            problems.push(format!(
                "question `{id}` marks more than one `<Option correct>`. A choice has one right option (line {line})"
            ));
            None
        }
    }
}

/// What an option says, as plain text: its words, maths as its TeX, an image
/// by its description, and a space between blocks, such as two paragraphs, with
/// every run of whitespace made one space.
fn plain_text(arena: &Arena<Mdast>, node: u32) -> String {
    fn collect(arena: &Arena<Mdast>, node: u32, out: &mut String) {
        let kind = MdastNodeType::from_u8(arena.get_node(node).node_type);
        match kind {
            Some(
                MdastNodeType::Text | MdastNodeType::InlineCode | MdastNodeType::InlineMath | MdastNodeType::Image,
            ) => {
                out.push_str(&text_content(arena, node));
            }
            _ => {
                for &child in arena.get_children(node) {
                    collect(arena, child, out);
                }
            }
        }
        if matches!(
            kind,
            Some(
                MdastNodeType::Paragraph
                    | MdastNodeType::Heading
                    | MdastNodeType::ListItem
                    | MdastNodeType::Code
                    | MdastNodeType::Blockquote
                    | MdastNodeType::TableCell
                    | MdastNodeType::MdxJsxFlowElement
            )
        ) {
            out.push(' ');
        }
    }
    let mut out = String::new();
    for &child in arena.get_children(node) {
        collect(arena, child, &mut out);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn input(id: &str, mdx: &Mdx, node: u32, line: u32, problems: &mut Vec<String>) -> Option<Check> {
    if !mdx.arena().get_children(node).is_empty() {
        problems.push(format!(
            "question `{id}` writes something inside `<Input>`. It closes itself: `<Input answer=\"…\" />` (line {line})"
        ));
    }
    let mut accept = None;
    for (attribute, value) in mdx.attributes(node) {
        match (attribute, value) {
            ("answer", Value::Literal(text)) => accept = Some(vec![text.to_string()]),
            ("answer", Value::Expression(code)) => match string_list(code) {
                Some(list) => accept = Some(list),
                None => problems.push(format!(
                    "question `{id}` gives `<Input>` an `answer` that is not a string or a list of strings, such as `answer={{[\"6\", \"six\"]}}` (line {line})"
                )),
            },
            ("answer", _) => problems.push(format!(
                "question `{id}` gives `<Input>` an `answer` with no value (line {line})"
            )),
            (other, _) => problems.push(format!(
                "question `{id}` gives `<Input>` `{other}`, which it does not take (line {line})"
            )),
        }
    }
    let accept = accept.unwrap_or_default();
    if accept.iter().all(|item| item.trim().is_empty()) {
        problems.push(format!("question `{id}` has an `<Input>` with no answer (line {line})"));
        return None;
    }
    Some(Check::Input { accept })
}

/// A list of strings written in JavaScript, `["6", 'six']`, and nothing else.
fn string_list(code: &str) -> Option<Vec<String>> {
    let allocator = Allocator::default();
    let expression = Parser::new(&allocator, code, SourceType::mjs())
        .parse_expression()
        .ok()?;
    let expression = match expression {
        Expression::ParenthesizedExpression(inner) => inner.unbox().expression,
        other => other,
    };
    let Expression::ArrayExpression(array) = expression else {
        return None;
    };
    array
        .elements
        .iter()
        .map(|element| match element {
            ArrayExpressionElement::StringLiteral(text) => Some(text.value.to_string()),
            ArrayExpressionElement::TemplateLiteral(template) if template.expressions.is_empty() => template
                .quasis
                .first()
                .and_then(|quasi| quasi.value.cooked)
                .map(|text| text.to_string()),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Read a question whose file imports the elements, on its first two lines.
    fn read(body: &str) -> Result<Check, String> {
        read_as_written(&format!(
            "import {{ Choice, Option, Input }} from \"parameter\"\n\n{body}"
        ))
    }

    fn read_as_written(body: &str) -> Result<Check, String> {
        match read_check("q", &Mdx::parse(body)) {
            (Some(check), problems) if problems.is_empty() => Ok(check),
            (_, problems) => Err(problems.join("; ")),
        }
    }

    #[test]
    fn a_choice_is_its_options_and_the_one_that_is_correct() {
        let check =
            read("Which?\n\n<Choice>\n  <Option>20</Option>\n  <Option correct>**25** and `x`</Option>\n</Choice>\n")
                .unwrap();
        assert_eq!(
            check,
            Check::Choice {
                options: vec!["20".into(), "25 and x".into()],
                correct: 1
            }
        );
        // Maths in an option is its TeX.
        assert_eq!(
            read(
                "Which?\n\n<Choice>\n  <Option>$x^2$</Option>\n  <Option correct>$3x^2$ exactly</Option>\n</Choice>\n"
            )
            .unwrap(),
            Check::Choice {
                options: vec!["x^2".into(), "3x^2 exactly".into()],
                correct: 1
            }
        );
        let inline = read("Pick <Choice><Option>a</Option><Option correct>b</Option></Choice>.\n").unwrap();
        // An option holds anything a body can: images, paragraphs, and components.
        let rich = read("import Note from './Note.tsx'\n\n<Choice>\n  <Option correct>\n    ![A balance, level](level.svg)\n\n    Both pans **level**.\n  </Option>\n  <Option>![A balance, tipped](tipped.svg)</Option>\n  <Option><Note pitch={660} /></Option>\n  {/* a comment among the options */}\n  <Option><Note pitch={880} /> An *octave*</Option>\n</Choice>\n").unwrap();
        assert_eq!(
            rich,
            Check::Choice {
                options: vec![
                    "A balance, level Both pans level.".into(),
                    "A balance, tipped".into(),
                    "option 3".into(),
                    "An octave".into()
                ],
                correct: 0
            }
        );
        assert!(matches!(inline, Check::Choice { correct: 1, .. }));
        for (body, said) in [
            (
                "<Choice>\n  <Option>a</Option>\n  <Option>b</Option>\n</Choice>\n",
                "no `<Option correct>`",
            ),
            (
                "<Choice>\n  <Option correct>a</Option>\n  <Option correct>b</Option>\n</Choice>\n",
                "more than one",
            ),
            ("<Choice>\n  <Option correct>a</Option>\n</Choice>\n", "fewer than two"),
            (
                "<Choice>\n  <Option correct>a</Option>\n  <Option>a</Option>\n</Choice>\n",
                "twice",
            ),
            (
                "<Choice>\n  <Option correct=\"yes\">a</Option>\n  <Option>b</Option>\n</Choice>\n",
                "a value",
            ),
            (
                "<Choice shuffle>\n  <Option correct>a</Option>\n  <Option>b</Option>\n</Choice>\n",
                "`shuffle`",
            ),
            (
                "<Choice>\n  Pick one.\n  <Option correct>a</Option>\n  <Option>b</Option>\n</Choice>\n",
                "other than an `<Option>`",
            ),
            ("<Option>a</Option>\n", "outside a `<Choice>`"),
        ] {
            let error = read(body).unwrap_err();
            assert!(error.contains(said), "{body}: {error}");
        }
    }

    #[test]
    fn an_input_takes_one_answer_or_a_list() {
        assert_eq!(
            read("What is 10% of 60? <Input answer=\"6\" />\n").unwrap(),
            Check::Input {
                accept: vec!["6".into()]
            }
        );
        assert_eq!(
            read("Boils at <Input answer={[\"100\", 'hundred', `100 °C`]} />.\n").unwrap(),
            Check::Input {
                accept: vec!["100".into(), "hundred".into(), "100 °C".into()]
            }
        );
        for (body, said) in [
            ("<Input />\n", "no answer"),
            ("<Input answer=\"\" />\n", "no answer"),
            ("<Input answer={six} />\n", "not a string or a list"),
            ("<Input answer={[\"6\", n]} />\n", "not a string or a list"),
            ("<Input answer=\"6\" size=\"3\" />\n", "`size`"),
            ("<Input answer=\"6\">6</Input>\n", "closes itself"),
        ] {
            let error = read(body).unwrap_err();
            assert!(error.contains(said), "{body}: {error}");
        }
    }

    #[test]
    fn an_input_can_stand_anywhere_text_can() {
        for body in [
            "- 2 + 3 = <Input answer=\"5\" />\n",
            "| sum | is |\n| - | - |\n| 2 + 3 | <Input answer=\"5\" /> |\n",
            "import Box from './Box.tsx'\n\n<Box>\n  Write it: <Input answer=\"5\" />\n</Box>\n",
        ] {
            assert_eq!(
                read(body).unwrap(),
                Check::Input {
                    accept: vec!["5".into()]
                },
                "{body}"
            );
        }
    }

    #[test]
    fn no_element_is_a_custom_question_and_two_is_an_error() {
        assert_eq!(read("import Ear from './Ear.tsx'\n\n<Ear />\n").unwrap(), Check::Custom);
        let error = read("<Input answer=\"a\" />\n\n<Choice><Option correct>a</Option><Option>b</Option></Choice>\n")
            .unwrap_err();
        assert!(error.contains("more than once") && error.contains("line 5"), "{error}");
        // The elements are the ones imported from `parameter`, by whatever name.
        assert_eq!(
            read_as_written("import { Input as Blank } from \"parameter\"\n\nIt is <Blank answer=\"5\" />.\n").unwrap(),
            Check::Input {
                accept: vec!["5".into()]
            }
        );
        // A `<Choice>` that is not imported from `parameter` is a component of the
        // course's own, and the question is answered by it.
        assert_eq!(
            read_as_written("import Choice from './Choice.tsx'\n\n<Choice><Option>a</Option></Choice>\n").unwrap(),
            Check::Custom
        );
        // In a code block, an element is only being shown.
        assert_eq!(read("```mdx\n<Input answer=\"a\" />\n```\n").unwrap(), Check::Custom);
    }
}
