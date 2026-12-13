//! What a question's body says about how it is answered: the course format,
//! section 4, "Answering a question".
//!
//! A question is answered with one of the player's elements, which it imports
//! from `parameter` and writes in its body: `<Choice>` and its `<Option>`s, or
//! `<Input>`. Their attributes are literals, so the answer is read here from
//! the body's syntax tree, with nothing run. A question with none of them is
//! answered by a component of the course's own.

use std::collections::BTreeMap;

use oxc::allocator::Allocator;
use oxc::ast::ast::{ArrayExpressionElement, Expression};
use oxc::parser::Parser;
use oxc::span::SourceType;
use oxc::syntax::module_record::ImportImportName;
use satteri_arena::{Arena, Mdast};
use satteri_ast::mdast::{
    MDX_ATTR_BOOLEAN_PROP, MDX_ATTR_EXPRESSION_PROP, MDX_ATTR_LITERAL_PROP, MdastNodeType, decode_mdx_jsx_attr,
    decode_mdx_jsx_attr_count, decode_mdx_jsx_element_name, text_content,
};
use satteri_pulldown_cmark::Options;

use crate::parse::Check;

/// What a body may hold: GitHub's Markdown, the TOML header between `+++`
/// lines as front matter, and MDX. Nothing else, so maths, YAML front matter,
/// and the rest of the parser's extensions are off.
pub const DIALECT: Options = Options::ENABLE_GFM
    .union(Options::ENABLE_TABLES)
    .union(Options::ENABLE_FOOTNOTES)
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_TASKLISTS)
    .union(Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS)
    .union(Options::ENABLE_MDX);

/// The elements of the `parameter` module that answer a question. Only a
/// question's own file uses them.
pub const ELEMENTS: [&str; 3] = ["Choice", "Option", "Input"];

/// The question elements a module imports from `parameter`: each name it is
/// known by in the module, and the element it is. `import { Choice as Pick }`
/// is `("Pick", "Choice")`. `code` is JavaScript or TypeScript, as `source_type` says.
pub fn imported_elements(code: &str, source_type: SourceType) -> Vec<(String, &'static str)> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, code, source_type).parse();
    parsed
        .module_record
        .import_entries
        .iter()
        .filter(|entry| entry.module_request.name == "parameter" && !entry.is_type)
        .filter_map(|entry| match &entry.import_name {
            ImportImportName::Name(name) => ELEMENTS
                .iter()
                .find(|element| **element == name.name.as_str())
                .map(|element| (entry.local_name.name.to_string(), *element)),
            _ => None,
        })
        .collect()
}

/// The `import` and `export` statements of an MDX file, as one module.
fn statements(arena: &Arena<Mdast>, source: &str) -> String {
    let mut code = String::new();
    for id in 0..arena.len() as u32 {
        let node = arena.get_node(id);
        if MdastNodeType::from_u8(node.node_type) == Some(MdastNodeType::MdxjsEsm)
            && let Some(text) = source.get(node.start_offset as usize..node.end_offset as usize)
        {
            code.push_str(text);
            code.push('\n');
        }
    }
    code
}

/// The question elements an MDX file imports from `parameter`, by the name
/// each is written with in it, and the line of the file the import is on.
pub fn imports_of_elements(source: &str) -> Vec<Element> {
    let (arena, _) = satteri_pulldown_cmark::parse(source, DIALECT);
    let mut found = Vec::new();
    for id in 0..arena.len() as u32 {
        let node = arena.get_node(id);
        if MdastNodeType::from_u8(node.node_type) == Some(MdastNodeType::MdxjsEsm)
            && let Some(text) = source.get(node.start_offset as usize..node.end_offset as usize)
        {
            for (_, element) in imported_elements(text, SourceType::mjs()) {
                found.push(Element {
                    name: element.to_string(),
                    line: node.start_line,
                });
            }
        }
    }
    found
}

/// Each element of the body, by the name it is written with, and the
/// question element it is when it is one of those the file imports.
struct Names(BTreeMap<String, &'static str>);

impl Names {
    fn of(arena: &Arena<Mdast>, source: &str) -> Self {
        Names(
            imported_elements(&statements(arena, source), SourceType::mjs())
                .into_iter()
                .collect(),
        )
    }

    /// The question element the node is, if it is one.
    fn element(&self, arena: &Arena<Mdast>, id: u32) -> Option<&'static str> {
        element_name(arena, id).and_then(|name| self.0.get(name).copied())
    }
}

/// One JSX element of a body, by its name, and the line of the file it starts on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub name: String,
    pub line: u32,
}

/// Every JSX element in an MDX file whose name starts with a capital, in order.
pub fn components(source: &str) -> Vec<Element> {
    let (arena, _) = satteri_pulldown_cmark::parse(source, DIALECT);
    let mut found = Vec::new();
    let mut stack = vec![0u32];
    while let Some(id) = stack.pop() {
        stack.extend(arena.get_children(id).iter().rev());
        if let Some(name) = element_name(&arena, id)
            && name.starts_with(|c: char| c.is_ascii_uppercase())
        {
            found.push(Element {
                name: name.to_string(),
                line: arena.get_node(id).start_line,
            });
        }
    }
    found
}

fn element_name(arena: &Arena<Mdast>, id: u32) -> Option<&str> {
    let node = arena.get_node(id);
    match MdastNodeType::from_u8(node.node_type) {
        Some(MdastNodeType::MdxJsxFlowElement | MdastNodeType::MdxJsxTextElement) => {
            Some(arena.get_str(decode_mdx_jsx_element_name(arena.get_type_data(id))))
        }
        _ => None,
    }
}

/// One attribute as written: `correct`, `answer="5"`, or `answer={[…]}`.
enum Value<'a> {
    Bare,
    Literal(&'a str),
    Expression(&'a str),
    Spread,
}

fn attributes(arena: &Arena<Mdast>, id: u32) -> Vec<(&str, Value<'_>)> {
    let data = arena.get_type_data(id);
    (0..decode_mdx_jsx_attr_count(data))
        .map(|index| {
            let (kind, name, value) = decode_mdx_jsx_attr(data, index);
            let value = match kind {
                MDX_ATTR_BOOLEAN_PROP => Value::Bare,
                MDX_ATTR_LITERAL_PROP => Value::Literal(arena.get_str(value)),
                MDX_ATTR_EXPRESSION_PROP => Value::Expression(arena.get_str(value)),
                _ => Value::Spread,
            };
            (arena.get_str(name), value)
        })
        .collect()
}

/// How the question in `source`, the whole file, is answered, and every
/// problem with how it is written. `id` is the question's name.
pub fn read_check(id: &str, source: &str) -> (Option<Check>, Vec<String>) {
    let (arena, _) = satteri_pulldown_cmark::parse(source, DIALECT);
    // The tree as it is from the root: a parser can leave nodes behind it
    // replaced, which are in the arena and not in the tree.
    let mut parents = vec![u32::MAX; arena.len()];
    let mut order = Vec::new();
    let mut stack = vec![0u32];
    while let Some(id) = stack.pop() {
        order.push(id);
        for &child in arena.get_children(id).iter().rev() {
            parents[child as usize] = id;
            stack.push(child);
        }
    }
    let names = Names::of(&arena, source);
    let mut problems = Vec::new();
    let mut asked: Vec<(u32, &str)> = Vec::new();
    for node in order {
        let Some(name) = names.element(&arena, node) else {
            continue;
        };
        let line = arena.get_node(node).start_line;
        match name {
            "Choice" | "Input" => asked.push((node, name)),
            "Option" => {
                let parent = parents[node as usize];
                if parent == u32::MAX || names.element(&arena, parent) != Some("Choice") {
                    problems.push(format!(
                        "question `{id}` has an `<Option>` outside a `<Choice>` (line {line})"
                    ));
                }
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
        "Choice" => choice(id, &arena, &names, node, line, &mut problems),
        _ => input(id, &arena, node, line, &mut problems),
    };
    (check, problems)
}

fn no_attributes(id: &str, arena: &Arena<Mdast>, node: u32, name: &str, line: u32, problems: &mut Vec<String>) {
    for (attribute, _) in attributes(arena, node) {
        problems.push(format!(
            "question `{id}` gives `<{name}>` `{attribute}`, which it does not take (line {line})"
        ));
    }
}

fn choice(
    id: &str,
    arena: &Arena<Mdast>,
    names: &Names,
    node: u32,
    line: u32,
    problems: &mut Vec<String>,
) -> Option<Check> {
    no_attributes(id, arena, node, "Choice", line, problems);
    let mut options = Vec::new();
    let mut correct = Vec::new();
    for &child in arena.get_children(node) {
        let child_line = arena.get_node(child).start_line;
        if names.element(arena, child) != Some("Option") {
            if !text_content(arena, child).trim().is_empty() || element_name(arena, child).is_some() {
                problems.push(format!(
                    "question `{id}` has something other than an `<Option>` in its `<Choice>` (line {child_line})"
                ));
            }
            continue;
        }
        for (attribute, value) in attributes(arena, child) {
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

/// What an option says, as plain text: its words, an image by its
/// description, and a space between blocks, such as two paragraphs, with
/// every run of whitespace made one space.
fn plain_text(arena: &Arena<Mdast>, node: u32) -> String {
    fn collect(arena: &Arena<Mdast>, node: u32, out: &mut String) {
        let kind = MdastNodeType::from_u8(arena.get_node(node).node_type);
        match kind {
            Some(MdastNodeType::Text | MdastNodeType::InlineCode | MdastNodeType::Image) => {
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

fn input(id: &str, arena: &Arena<Mdast>, node: u32, line: u32, problems: &mut Vec<String>) -> Option<Check> {
    if !arena.get_children(node).is_empty() {
        problems.push(format!(
            "question `{id}` writes something inside `<Input>`. It closes itself: `<Input answer=\"…\" />` (line {line})"
        ));
    }
    let mut accept = None;
    for (attribute, value) in attributes(arena, node) {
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
        match read_check("q", body) {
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
        assert_eq!(
            imports_of_elements(
                "+++\n+++\nimport { Choice, Option as O } from 'parameter'\nimport { useKeys } from 'parameter'\n\nText.\n"
            ),
            vec![
                Element {
                    name: "Choice".into(),
                    line: 3
                },
                Element {
                    name: "Option".into(),
                    line: 3
                }
            ]
        );
        // In a code block, an element is only being shown.
        assert_eq!(read("```mdx\n<Input answer=\"a\" />\n```\n").unwrap(), Check::Custom);
    }

    #[test]
    fn the_capitalised_elements_of_a_body_are_found_with_their_lines() {
        let found =
            components("+++\npass = 1\n+++\n\nText <Tap />.\n\n<Choice>\n<Option>a</Option>\n</Choice>\n\n<b>x</b>\n");
        let names: Vec<_> = found.iter().map(|e| (e.name.as_str(), e.line)).collect();
        assert_eq!(names, vec![("Tap", 5), ("Choice", 7), ("Option", 8)]);
    }
}
