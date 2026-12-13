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
    source: String,
    /// The tree in document order, from the root. A parser can leave behind
    /// nodes it replaced, which are in the arena and not in the tree.
    order: Vec<u32>,
    /// Each node's parent, by its id. The root's is `u32::MAX`.
    parents: Vec<u32>,
    statements: Vec<Statements>,
}

impl Mdx {
    /// Parse a whole file, header and all, so that a line is a line of the file.
    pub fn parse(source: &str) -> Self {
        let (arena, _) = satteri_pulldown_cmark::parse(source, DIALECT);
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
                let code = source.get(node.start_offset as usize..node.end_offset as usize)?;
                Some(read_statements(code, node.start_line))
            })
            .collect();
        Mdx {
            arena,
            source: source.to_string(),
            order,
            parents,
            statements,
        }
    }

    pub(crate) fn arena(&self) -> &Arena<Mdast> {
        &self.arena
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
        &self.source
    }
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
