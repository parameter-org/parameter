//! The course `parameter init` writes: small, and passing every check, with
//! a question of each way to answer one. The files are in `template/`, beside `src/`.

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

/// Every file of a new course, filled in: the title, the source, the version of
/// Parameter it is written for, and the version of the types it installs,
/// which is this command's own.
pub fn files(title: &str, source: &str) -> Vec<(&'static str, String)> {
    FILES
        .iter()
        .map(|(path, text)| {
            let text = text
                .replace("{{title_toml}}", &toml_edit::Value::from(title).to_string())
                .replace("{{title}}", title)
                .replace("{{source_toml}}", &toml_edit::Value::from(source).to_string())
                .replace("{{parameter}}", &parameter_course::VERSION.to_string())
                .replace("{{version}}", env!("CARGO_PKG_VERSION"));
            (*path, text)
        })
        .collect()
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
    }

    #[test]
    fn a_title_is_written_as_each_file_needs_it() {
        let title = "A \"quoted\" \\ title";
        let files = files(title, "example.com/t");
        let file = |name: &str| &files.iter().find(|(path, _)| *path == name).unwrap().1;
        // TOML reads back the title as it was given, and the README shows it as it is.
        let manifest: toml::Table = toml::from_str(file("parameter.toml")).unwrap();
        assert_eq!(manifest["course"]["title"].as_str(), Some(title));
        assert_eq!(manifest["course"]["source"].as_str(), Some("example.com/t"));
        assert!(file("README.md").starts_with(&format!("# {title}\n")));
    }

    #[test]
    fn a_new_course_is_for_this_version_and_installs_its_types() {
        let files = files("T", "example.com/t");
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
