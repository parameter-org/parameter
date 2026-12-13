//! The builder compiles the tree it parsed, so that a body is parsed once.
//! That has to be what Sätteri's own `compile` makes of the text: this
//! compares the two for every MDX file in the repository, and fails when an
//! upgrade of Sätteri makes them differ.

use std::path::{Path, PathBuf};

use parameter_course::{DIALECT, Mdx};

fn mdx_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            mdx_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "mdx") {
            found.push(path);
        }
    }
}

#[test]
fn compiling_the_parsed_tree_is_compiling_the_text() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in ["examples", "conformance", "crates/parameter-cli/template"] {
        mdx_files(&root.join(dir), &mut files);
    }
    assert!(files.len() > 100, "{}", files.len());
    for file in &files {
        let source = std::fs::read_to_string(file).unwrap();
        let text = satteri_mdxjs::compile(&source, &Default::default(), DIALECT).ok();
        let mdx = Mdx::parse(&source);
        let tree = mdx.syntax_errors().is_empty().then(|| {
            let mut hast = satteri_ast::hast::mdast_arena_to_hast_arena_with_options(mdx.arena(), &Default::default());
            hast.mdx = true;
            satteri_mdxjs::compile_hast_arena(&hast, &Default::default()).ok()
        });
        assert_eq!(tree.flatten(), text, "{}", file.display());
    }
}
