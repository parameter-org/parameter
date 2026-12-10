//! The course `parameter new` writes: small, and passing every check, with
//! one question of each kind. The files are in `template/`, beside `src/`.

/// Each file, by its path in a new course. `{{name}}` and `{{title}}` are
/// filled in.
const FILES: &[(&str, &str)] = &[
    ("parameter.toml", include_str!("../template/parameter.toml")),
    ("README.md", include_str!("../template/README.md")),
    (".gitignore", include_str!("../template/gitignore")),
    ("package.json", include_str!("../template/package.json")),
    ("tsconfig.json", include_str!("../template/tsconfig.json")),
    // The description of the `parameter` module, from packages/course.
    ("parameter.d.ts", include_str!("../assets/parameter.d.ts")),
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

/// Every file of a new course, filled in.
pub fn files(name: &str, title: &str) -> Vec<(&'static str, String)> {
    FILES
        .iter()
        .map(|(path, text)| {
            (
                *path,
                text.replace("{{name}}", name).replace("{{title}}", &escape(title)),
            )
        })
        .collect()
}

/// A title as it can sit between the quotes of a TOML string.
fn escape(title: &str) -> String {
    title.replace('\\', "\\\\").replace('"', "\\\"")
}

/// The name a folder gives a course: lowercase, with anything else a `-`.
pub fn name_from(folder: &str) -> String {
    let mut name = String::new();
    for c in folder.chars() {
        if c.is_ascii_alphanumeric() {
            name.push(c.to_ascii_lowercase());
        } else if !name.ends_with('-') {
            name.push('-');
        }
    }
    name.trim_matches('-').to_string()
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
        assert_eq!(name_from("My Course_2"), "my-course-2");
        assert_eq!(name_from("--x--"), "x");
        assert_eq!(title_from("music-theory"), "Music theory");
        assert_eq!(escape("A \"quoted\" title"), "A \\\"quoted\\\" title");
    }
}
