//! One MDX file of a course, parsed once.
//!
//! A lesson, a question, or a snippet is read with Sätteri's MDX parser, in the
//! dialect the course format pins, and its `import` and `export` statements
//! with oxc. Everything a tool needs to know about the file without running
//! it comes from that one tree: what it links to, which components it uses
//! and which of them it neither imports nor defines, its links, and, for a
//! question, how it is answered ([`crate::body`]). Nothing here reads lines
//! of text, so an element in a code block, or an import written over several
//! lines, is what the parser says it is.

use std::collections::BTreeSet;

use oxc::allocator::Allocator;
use oxc::parser::Parser;
use oxc::semantic::SemanticBuilder;
use oxc::span::SourceType;
use oxc::syntax::module_record::ImportImportName;
use satteri_arena::{Arena, Mdast};
use satteri_ast::mdast::{
    DefinitionData, ImageData, LinkData, MDX_ATTR_BOOLEAN_PROP, MDX_ATTR_EXPRESSION_PROP, MDX_ATTR_LITERAL_PROP,
    MdastNodeType, decode_mdx_jsx_attr, decode_mdx_jsx_attr_count, decode_mdx_jsx_element_name,
};
use satteri_pulldown_cmark::Options;

/// What a body may hold: GitHub's Markdown with its alerts, definition lists,
/// subscript and superscript, TeX maths between dollar signs, the TOML header
/// between `+++` lines as front matter, and MDX. Nothing else, so YAML front
/// matter, directives, wikilinks, smart punctuation, and the rest are off.
pub const DIALECT: Options = Options::ENABLE_GFM
    .union(Options::ENABLE_MATH)
    .union(Options::ENABLE_GITHUB_ALERTS)
    .union(Options::ENABLE_DEFINITION_LIST)
    .union(Options::ENABLE_SUPERSCRIPT)
    .union(Options::ENABLE_SUBSCRIPT)
    .union(Options::ENABLE_TABLES)
    .union(Options::ENABLE_FOOTNOTES)
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_TASKLISTS)
    .union(Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS)
    .union(Options::ENABLE_MDX);

/// The elements of the `parameter` module that answer a question. Only a
/// question's own file uses them.
pub const ELEMENTS: [&str; 3] = ["Choice", "Option", "Input"];

/// What a body refers to outside itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reference {
    /// The specifier of an `import`, or of an `export … from`.
    Import(String),
    /// A Markdown image whose address is not a web address.
    Image { address: String, described: bool },
    /// A tag written with a plain path, `src="clip.mp3"`.
    Source(String),
}

/// A JSX element or a name in a file, and the line of the file it is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub name: String,
    pub line: u32,
}

/// One block of `import` and `export` statements, as oxc reads it.
struct Statements {
    line: u32,
    /// Every module it imports or exports from, in order.
    specifiers: Vec<String>,
    /// The question elements it imports from `parameter`: the name each is
    /// known by in the file, and the element it is.
    elements: Vec<(String, &'static str)>,
    /// Every name it binds: what it imports, and what it declares.
    bound: Vec<String>,
}

/// An MDX file, parsed.
pub struct Mdx {
    arena: Arena<Mdast>,
    /// The file as it was given.
    text: String,
    /// The file as it was parsed, with its indentation's tabs made spaces.
    /// It has the same lines as `text`.
    parsed: String,
    /// What the parser could not read: a byte offset in `parsed`, and why.
    errors: Vec<(usize, String)>,
    /// The tree in document order, from the root. A parser can leave behind
    /// nodes it replaced, which are in the arena and not in the tree.
    order: Vec<u32>,
    /// Each node's parent, by its id. The root's is `u32::MAX`.
    parents: Vec<u32>,
    statements: Vec<Statements>,
}

impl Mdx {
    /// Parse a whole file, header and all, so that a line is a line of the file.
    pub fn parse(original: &str) -> Self {
        let source = expand_tabs(original);
        let (arena, errors) = satteri_pulldown_cmark::parse(&source, DIALECT);
        let source_text = source.as_str();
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
        let statements = order
            .iter()
            .filter_map(|&id| {
                let node = arena.get_node(id);
                if MdastNodeType::from_u8(node.node_type) != Some(MdastNodeType::MdxjsEsm) {
                    return None;
                }
                let code = source_text.get(node.start_offset as usize..node.end_offset as usize)?;
                Some(read_statements(code, node.start_line))
            })
            .collect();
        Mdx {
            arena,
            text: original.to_string(),
            parsed: source,
            errors,
            order,
            parents,
            statements,
        }
    }

    /// The tree, as Sätteri's arena, for compiling it.
    pub fn arena(&self) -> &Arena<Mdast> {
        &self.arena
    }

    /// What the parser could not read, such as an unclosed tag or brace: each
    /// message, and the line of the file it is on.
    pub fn syntax_errors(&self) -> Vec<Element> {
        let text = satteri_pulldown_cmark::strip_leading_bom(&self.parsed);
        self.errors
            .iter()
            .map(|(offset, reason)| Element {
                name: reason.clone(),
                line: text
                    .get(..*offset)
                    .map_or(1, |before| before.matches('\n').count() as u32 + 1),
            })
            .collect()
    }

    /// The file's TOML header, between its first `+++` line and the next, and
    /// the body after it, both as written. A file whose first line is not
    /// `+++` has an empty header, and is all body.
    pub fn header(&self) -> Result<Header<'_>, String> {
        let original = self.text.strip_prefix('\u{feff}').unwrap_or(&self.text);
        let header = self.nodes().find(|&id| {
            matches!(
                MdastNodeType::from_u8(self.arena.get_node(id).node_type),
                Some(MdastNodeType::Toml | MdastNodeType::Yaml)
            )
        });
        let Some(id) = header else {
            if original.lines().next().is_some_and(|line| line.trim_end() == "+++") {
                return Err("the header opens with `+++` and never closes".to_string());
            }
            return Ok(Header {
                toml: "",
                body: original,
            });
        };
        let node = self.arena.get_node(id);
        // The parser's lines are the file's, so the header is the lines
        // between the two it starts and ends on, in the file as written.
        let start = line_start(original, node.start_line + 1);
        let end = line_start(original, node.end_line);
        let after = line_start(original, node.end_line + 1);
        Ok(Header {
            toml: &original[start..end.max(start)],
            body: &original[after..],
        })
    }

    /// The nodes in document order.
    pub(crate) fn nodes(&self) -> impl Iterator<Item = u32> + '_ {
        self.order.iter().copied()
    }

    pub(crate) fn parent(&self, id: u32) -> Option<u32> {
        let parent = self.parents[id as usize];
        (parent != u32::MAX).then_some(parent)
    }

    pub(crate) fn line(&self, id: u32) -> u32 {
        self.arena.get_node(id).start_line
    }

    /// The name of a JSX element as written, such as `Choice` or `x.Tap`.
    pub(crate) fn element_name(&self, id: u32) -> Option<&str> {
        let node = self.arena.get_node(id);
        match MdastNodeType::from_u8(node.node_type) {
            Some(MdastNodeType::MdxJsxFlowElement | MdastNodeType::MdxJsxTextElement) => Some(
                self.arena
                    .get_str(decode_mdx_jsx_element_name(self.arena.get_type_data(id))),
            ),
            _ => None,
        }
    }

    /// A JSX element's attributes, as written.
    pub(crate) fn attributes(&self, id: u32) -> Vec<(&str, Value<'_>)> {
        let data = self.arena.get_type_data(id);
        (0..decode_mdx_jsx_attr_count(data))
            .map(|index| {
                let (kind, name, value) = decode_mdx_jsx_attr(data, index);
                let value = match kind {
                    MDX_ATTR_BOOLEAN_PROP => Value::Bare,
                    MDX_ATTR_LITERAL_PROP => Value::Literal(self.arena.get_str(value)),
                    MDX_ATTR_EXPRESSION_PROP => Value::Expression(self.arena.get_str(value)),
                    _ => Value::Spread,
                };
                (self.arena.get_str(name), value)
            })
            .collect()
    }

    /// The question element a node is, by the names the file imports the
    /// elements under: with `import { Input as Blank } from "parameter"`, a
    /// `<Blank>` is `Input`, and a `<Choice>` nothing imported is no element.
    pub(crate) fn question_element(&self, id: u32) -> Option<&'static str> {
        let name = self.element_name(id)?;
        self.statements
            .iter()
            .flat_map(|statements| &statements.elements)
            .find(|(local, _)| local == name)
            .map(|(_, element)| *element)
    }

    /// Every module the file imports, every image of the course it shows,
    /// and every tag it gives a plain `src` path, in document order.
    pub fn references(&self) -> Vec<Reference> {
        let mut found = Vec::new();
        let mut statements = self.statements.iter();
        for id in self.nodes() {
            let node = self.arena.get_node(id);
            match MdastNodeType::from_u8(node.node_type) {
                Some(MdastNodeType::MdxjsEsm) => {
                    if let Some(statements) = statements.next() {
                        found.extend(statements.specifiers.iter().cloned().map(Reference::Import));
                    }
                }
                Some(MdastNodeType::Image) => {
                    let image = ImageData::from_bytes(self.arena.get_type_data(id));
                    let address = self.arena.get_str(image.url);
                    if is_course_path(address) {
                        found.push(Reference::Image {
                            address: address.to_string(),
                            described: !self.arena.get_str(image.alt).trim().is_empty(),
                        });
                    }
                }
                Some(MdastNodeType::MdxJsxFlowElement | MdastNodeType::MdxJsxTextElement) => {
                    for (name, value) in self.attributes(id) {
                        if let ("src", Value::Literal(address)) = (name, value)
                            && is_course_path(address)
                        {
                            found.push(Reference::Source(address.to_string()));
                        }
                    }
                }
                _ => {}
            }
        }
        found
    }

    /// Every JSX element whose name starts with a capital, in document order.
    pub fn components(&self) -> Vec<Element> {
        self.nodes()
            .filter_map(|id| {
                let name = self.element_name(id)?;
                name.starts_with(|c: char| c.is_ascii_uppercase()).then(|| Element {
                    name: name.to_string(),
                    line: self.line(id),
                })
            })
            .collect()
    }

    /// Every component the file uses and neither imports nor defines, by the
    /// name that is missing: for `<x.Tap>`, `x`. A lowercase tag is an HTML
    /// element, and needs nothing.
    pub fn undefined_components(&self) -> Vec<Element> {
        let bound: BTreeSet<&str> = self
            .statements
            .iter()
            .flat_map(|statements| statements.bound.iter().map(String::as_str))
            .collect();
        self.nodes()
            .filter_map(|id| {
                let name = self.element_name(id)?;
                // A fragment, `<>`, has no name.
                let root = name.split(['.', ':']).next().filter(|root| !root.is_empty())?;
                let component = name.contains('.') || root.starts_with(|c: char| c.is_ascii_uppercase());
                (component && !bound.contains(root)).then(|| Element {
                    name: root.to_string(),
                    line: self.line(id),
                })
            })
            .collect()
    }

    /// The question elements the file imports from `parameter`, each by its
    /// name in `parameter`, with the line of its import.
    pub fn imported_elements(&self) -> Vec<Element> {
        self.statements
            .iter()
            .flat_map(|statements| {
                statements.elements.iter().map(|(_, element)| Element {
                    name: element.to_string(),
                    line: statements.line,
                })
            })
            .collect()
    }

    /// Every Markdown link and link definition, by its address, with its line.
    pub fn links(&self) -> Vec<Element> {
        self.nodes()
            .filter_map(|id| {
                let node = self.arena.get_node(id);
                let url = match MdastNodeType::from_u8(node.node_type) {
                    Some(MdastNodeType::Link) => LinkData::from_bytes(self.arena.get_type_data(id)).url,
                    Some(MdastNodeType::Definition) => DefinitionData::from_bytes(self.arena.get_type_data(id)).url,
                    _ => return None,
                };
                Some(Element {
                    name: self.arena.get_str(url).to_string(),
                    line: node.start_line,
                })
            })
            .collect()
    }

    /// The file as it was given.
    pub fn source(&self) -> &str {
        &self.text
    }
}

/// A file's header and body, as [`Mdx::header`] finds them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header<'a> {
    /// The TOML between the `+++` lines, each line with its ending.
    pub toml: &'a str,
    /// Everything after the closing `+++` line.
    pub body: &'a str,
}

/// The byte offset at which a line of `text` starts, from 1. A line past the
/// end starts at the end.
fn line_start(text: &str, line: u32) -> usize {
    if line <= 1 {
        return 0;
    }
    text.match_indices('\n')
        .nth(line as usize - 2)
        .map_or(text.len(), |(at, _)| at + 1)
}

/// Each tab in a line's indentation made spaces, to the next multiple of four,
/// as Sätteri's own compile does before it parses (`expand_tabs` in
/// satteri-mdxjs, MIT): `markdown-rs` and micromark read a tab in a list
/// item differently, and spaces read the same in both. Lines stay as they are.
fn expand_tabs(value: &str) -> String {
    if !value.contains('\t') {
        return value.to_string();
    }
    let mut out = String::with_capacity(value.len());
    for line in value.split('\n') {
        let mut column = 0usize;
        let mut indent = true;
        for ch in line.chars() {
            if indent && ch == '\t' {
                let spaces = 4 - (column % 4);
                out.extend(std::iter::repeat_n(' ', spaces));
                column += spaces;
            } else {
                if ch != ' ' {
                    indent = false;
                }
                out.push(ch);
                column += 1;
            }
        }
        out.push('\n');
    }
    if !value.ends_with('\n') {
        out.pop();
    }
    out
}

/// One attribute as written: `correct`, `answer="5"`, or `answer={[…]}`.
pub(crate) enum Value<'a> {
    Bare,
    Literal(&'a str),
    Expression(&'a str),
    Spread,
}

/// Whether an address is a file of the course, and not on the web.
fn is_course_path(address: &str) -> bool {
    !address.is_empty() && !address.contains("://") && !address.starts_with("data:") && !address.starts_with("//")
}

fn read_statements(code: &str, line: u32) -> Statements {
    let allocator = Allocator::default();
    // A component written in the body, `export function Tap() { return <b /> }`, is JSX.
    let parsed = Parser::new(&allocator, code, SourceType::mjs().with_jsx(true)).parse();
    let mut specifiers: Vec<(u32, String)> = parsed
        .module_record
        .requested_modules
        .iter()
        .flat_map(|(specifier, requests)| {
            requests
                .iter()
                .map(move |request| (request.span.start, specifier.to_string()))
        })
        .collect();
    specifiers.sort();
    let scoping = SemanticBuilder::new().build(&parsed.program).semantic.into_scoping();
    let bound = scoping
        .iter_bindings_in(scoping.root_scope_id())
        .map(|symbol| scoping.symbol_name(symbol).to_string())
        .collect();
    Statements {
        line,
        specifiers: specifiers.into_iter().map(|(_, specifier)| specifier).collect(),
        elements: element_imports(&parsed.module_record),
        bound,
    }
}

fn element_imports(record: &oxc::syntax::module_record::ModuleRecord<'_>) -> Vec<(String, &'static str)> {
    record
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

/// The question elements a module of JavaScript or TypeScript imports from
/// `parameter`: each name it is known by in the module, and the element it
/// is. `import { Choice as Pick }` is `("Pick", "Choice")`.
pub fn imported_elements(code: &str, source_type: SourceType) -> Vec<(String, &'static str)> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, code, source_type).parse();
    element_imports(&parsed.module_record)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_come_from_the_tree_and_not_from_lines() {
        let file = "+++\ntitle = \"T\"\n+++\n\nimport Tuner from \"./Tuner.tsx\"\nimport {\n  useQuestion,\n} from 'parameter'\nexport { Chart } from \"./Chart.tsx\"\n\nA fifth.\n\n![String](./string.svg) and ![](bare.svg) and ![Web](https://example.com/a.png)\n\n<audio src=\"clip.mp3\" />\n\n```js\nimport nothing from \"./ignored\"\n```\n\nA tag takes `src=\"a path\"` only in a code span, and ![x](y.svg) is shown in `![x](y.svg)`.\n";
        assert_eq!(
            Mdx::parse(file).references(),
            vec![
                Reference::Import("./Tuner.tsx".into()),
                Reference::Import("parameter".into()),
                Reference::Import("./Chart.tsx".into()),
                Reference::Image {
                    address: "./string.svg".into(),
                    described: true
                },
                Reference::Image {
                    address: "bare.svg".into(),
                    described: false
                },
                Reference::Source("clip.mp3".into()),
                Reference::Image {
                    address: "y.svg".into(),
                    described: true
                },
            ]
        );
    }

    #[test]
    fn a_component_is_imported_or_defined_and_an_html_tag_needs_nothing() {
        let file = "import Tap from './Tap.tsx'\nimport * as icons from './icons.ts'\nexport function Local() { return <b>local</b> }\nexport const { Pair } = { Pair: null }\n\n<Tap /> <Local /> <Pair /> <icons.Star /> <details>x</details> <>y</>\n\n<Gone />\n\n<x.Tap />\n\n```mdx\n<InCode />\n```\n";
        let missing: Vec<_> = Mdx::parse(file)
            .undefined_components()
            .into_iter()
            .map(|element| (element.name, element.line))
            .collect();
        assert_eq!(missing, vec![("Gone".to_string(), 8), ("x".to_string(), 10)]);
    }

    #[test]
    fn the_question_elements_are_found_by_their_import() {
        let file = "+++\n+++\nimport { Choice, Option as O } from 'parameter'\nimport { useKeys } from 'parameter'\nimport type { Result } from 'parameter'\n\nText.\n";
        assert_eq!(
            Mdx::parse(file).imported_elements(),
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
    }

    #[test]
    fn the_header_is_the_parsers_and_its_lines_are_as_written() {
        let header = |text: &str| {
            Mdx::parse(text)
                .header()
                .map(|h| (h.toml.to_string(), h.body.to_string()))
        };
        assert_eq!(
            header("+++\na = 1\n+++\nBody\n").unwrap(),
            ("a = 1\n".into(), "Body\n".into())
        );
        assert_eq!(header("Body only\n").unwrap(), ("".into(), "Body only\n".into()));
        assert_eq!(header("+++\n+++\n").unwrap(), ("".into(), "".into()));
        assert_eq!(
            header("+++\r\n\ta = 1\r\n+++\r\nBody\r\n").unwrap(),
            ("\ta = 1\r\n".into(), "Body\r\n".into())
        );
        assert_eq!(
            header("\u{feff}+++\na = 1\n+++\nBody\n").unwrap(),
            ("a = 1\n".into(), "Body\n".into())
        );
        assert!(header("+++\na = 1\nBody\n").unwrap_err().contains("never closes"));
        // A `+++` block after the first line is not a header.
        assert_eq!(header("Text\n\n+++\na = 1\n+++\n").unwrap().0, "");
    }

    #[test]
    fn what_the_parser_cannot_read_is_reported_with_its_line() {
        let errors = Mdx::parse("+++\n+++\n\nText {oops\n").syntax_errors();
        assert_eq!(errors.len(), 1);
        assert!(
            errors[0].name.contains("closing brace") && errors[0].line == 4,
            "{errors:?}"
        );
        assert!(Mdx::parse("Fine.\n").syntax_errors().is_empty());
    }

    #[test]
    fn links_and_definitions_are_found_with_their_lines() {
        let links: Vec<_> = Mdx::parse("[a](https://a.example)\n\n[b][1]\n\n[1]: notes.pdf\n")
            .links()
            .into_iter()
            .map(|link| (link.name, link.line))
            .collect();
        assert_eq!(
            links,
            // A reference link, `[b][1]`, has its address on its definition.
            vec![("https://a.example".to_string(), 1), ("notes.pdf".to_string(), 5)]
        );
    }
}
