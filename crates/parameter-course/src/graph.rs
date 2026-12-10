//! The edges between topics, checked: Course format 4, section 5. A course
//! whose prerequisites or practice edges name a topic that is not there, name
//! the topic itself, or go round in a circle is refused. This is a rule of the
//! course, so it is checked here, with no scheduler.

use std::collections::BTreeMap;

/// One topic's edges: its name, what it requires, and what it practices.
pub(crate) struct Edges<'a> {
    pub name: &'a str,
    pub requires: &'a [String],
    pub practice: &'a [String],
}

/// A problem with an edge, and the topic whose header has the edge.
pub(crate) struct Problem {
    pub topic: String,
    pub message: String,
}

/// Every problem with the edges.
pub(crate) fn check_edges(topics: &[Edges<'_>]) -> Vec<Problem> {
    let known: Vec<&str> = topics.iter().map(|topic| topic.name).collect();
    let mut problems = Vec::new();
    let mut requires: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut practice: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for topic in topics {
        let mut problem = |message: String| {
            problems.push(Problem {
                topic: topic.name.to_string(),
                message,
            });
        };
        for (key, names) in [("requires", topic.requires), ("practice", topic.practice)] {
            for name in names {
                if name == topic.name {
                    problem(format!("`{}` names itself in `{key}`", topic.name));
                } else if !known.contains(&name.as_str()) {
                    problem(format!("`{key}` names `{name}`, which is not a topic of this course"));
                }
            }
        }
        let present = |names: &[String]| {
            names
                .iter()
                .filter(|name| known.contains(&name.as_str()) && name.as_str() != topic.name)
                .cloned()
                .collect()
        };
        requires.insert(topic.name.to_string(), present(topic.requires));
        practice.insert(topic.name.to_string(), present(topic.practice));
    }
    problems.extend(cycle(&requires, "requires"));
    problems.extend(cycle(&practice, "practice"));
    problems
}

/// The first cycle in `edges`, reported at the topic whose edge closes it.
fn cycle(edges: &BTreeMap<String, Vec<String>>, key: &str) -> Option<Problem> {
    // 1 is on the current path, 2 is finished.
    let mut color: BTreeMap<&str, u8> = BTreeMap::new();
    for start in edges.keys() {
        if color.contains_key(start.as_str()) {
            continue;
        }
        let mut stack: Vec<(&str, usize)> = vec![(start.as_str(), 0)];
        color.insert(start, 1);
        while let Some((node, next)) = stack.pop() {
            let children = edges.get(node).map(Vec::as_slice).unwrap_or(&[]);
            let Some(child) = children.get(next) else {
                color.insert(node, 2);
                continue;
            };
            stack.push((node, next + 1));
            match color.get(child.as_str()) {
                Some(1) => {
                    let path: Vec<&str> = stack.iter().map(|(name, _)| *name).collect();
                    let from = path.iter().position(|name| *name == child.as_str()).unwrap_or(0);
                    let mut circle: Vec<&str> = path[from..].to_vec();
                    circle.push(child);
                    return Some(Problem {
                        topic: node.to_string(),
                        message: format!("the `{key}` edges go round in a cycle: {}", circle.join(" → ")),
                    });
                }
                Some(_) => {}
                None => {
                    color.insert(child, 1);
                    stack.push((child, 0));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn topic<'a>(name: &'a str, requires: &'a [String], practice: &'a [String]) -> Edges<'a> {
        Edges {
            name,
            requires,
            practice,
        }
    }

    #[test]
    fn each_problem_names_the_topic_whose_edge_it_is() {
        let a_needs = vec!["b".to_string()];
        let b_needs = vec!["a".to_string(), "gone".to_string()];
        let none: Vec<String> = Vec::new();
        let problems = check_edges(&[topic("a", &a_needs, &none), topic("b", &b_needs, &none)]);
        let found: Vec<(String, String)> = problems.into_iter().map(|p| (p.topic, p.message)).collect();
        assert!(
            found
                .iter()
                .any(|(topic, message)| topic == "b" && message.contains("`gone`")),
            "{found:?}"
        );
        assert!(
            found
                .iter()
                .any(|(_, message)| message.contains("cycle: a → b → a") || message.contains("cycle: b → a → b")),
            "{found:?}"
        );
    }
}
