//! The course `parameter init` writes: small, and passing every check, with
//! one question of each kind. The files are in `template/`, beside `src/`.

/// Each file, by its path in a new course. `{{title}}` is filled in.
const FILES: &[(&str, &str)] = &[
    ("parameter.toml", include_str!("../template/parameter.toml")),
    ("README.md", include_str!("../template/README.md")),
    (".gitignore", include_str!("../template/gitignore")),
    ("package.json", include_str!("../template/package.json")),
    ("tsconfig.json", include_str!("../template/tsconfig.json")),
    (
        "src/01-getting-started/topic.mdx",
        include_str!("../template/src/01-getting-started/topic.mdx"),
    ),
    (
        "src/01-getting-started/01-a-typed-answer/question.mdx",
        include_str!("../template/src/01-getting-started/01-a-typed-answer/question.mdx"),
    ),
    (
        "src/01-getting-started/02-a-choice/question.mdx",
        include_str!("../template/src/01-getting-started/02-a-choice/question.mdx"),
    ),
    (
        "src/01-getting-started/03-in-your-own-words/question.mdx",
        include_str!("../template/src/01-getting-started/03-in-your-own-words/question.mdx"),
    ),
    (
        "src/02-components/topic.mdx",
        include_str!("../template/src/02-components/topic.mdx"),
    ),
    (
        "src/02-components/01-pick-one/question.mdx",
        include_str!("../template/src/02-components/01-pick-one/question.mdx"),
    ),
    (
        "src/components/Pick.tsx",
        include_str!("../template/src/components/Pick.tsx"),
    ),
];

/// Every file of a new course, filled in: the title, the version of
/// Parameter it is written for, and the version of the types it installs,
/// which is this command's own.
pub fn files(title: &str) -> Vec<(&'static str, String)> {
    FILES
        .iter()
        .map(|(path, text)| {
            let text = text
                .replace("{{title}}", &escape(title))
                .replace("{{parameter}}", &parameter_course::VERSION.to_string())
                .replace("{{version}}", env!("CARGO_PKG_VERSION"));
            (*path, text)
        })
        .collect()
}

/// A title as it can sit between the quotes of a TOML string.
fn escape(title: &str) -> String {
    title.replace('\\', "\\\\").replace('"', "\\\"")
}

/// The title a folder gives a course: its words, the first one capitalised.
pub fn title_from(folder: &str) -> String {
    let words = folder.replace(['-', '_'], " ");
    let mut chars = words.trim().chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => "A new course".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_names_and_titles_a_course() {
        assert_eq!(title_from("music-theory"), "Music theory");
        assert_eq!(escape("A \"quoted\" title"), "A \\\"quoted\\\" title");
    }

    #[test]
    fn a_new_course_is_for_this_version_and_installs_its_types() {
        let files = files("T");
        let file = |name: &str| &files.iter().find(|(path, _)| *path == name).unwrap().1;
        assert!(file("parameter.toml").contains(&format!("parameter = \"{}\"", parameter_course::VERSION)));
        let version = env!("CARGO_PKG_VERSION");
        assert!(file("package.json").contains(&format!("/v{version}/parameter-org-types-{version}.tgz")));
        assert!(files.iter().all(|(_, text)| !text.contains("{{")));
    }

    /// Parameter has one version. The types package is released with it, so
    /// its version is the workspace's.
    #[test]
    fn the_types_package_has_the_one_version() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packages/types/package.json");
        let package: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(
            package["version"],
            env!("CARGO_PKG_VERSION"),
            "packages/types/package.json"
        );
    }
}
