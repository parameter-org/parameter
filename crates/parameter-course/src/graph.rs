//! The edges between topics, checked. A course whose prerequisites or
//! practice edges name a topic that is not there, name the topic itself, or
//! go round in a circle is refused. This is a rule of the course, so it is
//! checked here, with no scheduler.

use std::collections::BTreeMap;

use crate::error::{Error, err};

/// One topic's edges: its name, what it requires, and what it practices.
pub(crate) struct Edges<'a> {
    pub name: &'a str,
    pub requires: &'a [String],
    pub practice: &'a [String],
}

/// Every problem with the edges, or nothing.
pub(crate) fn check_edges(topics: &[Edges<'_>]) -> Result<(), Error> {
    let known: Vec<&str> = topics.iter().map(|topic| topic.name).collect();
    let mut requires: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut practice: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for topic in topics {
        for required in topic.requires {
            if required == topic.name {
                return Err(err(format!("topic '{}' requires itself", topic.name)));
            }
            if !known.contains(&required.as_str()) {
                return Err(err(format!("topic '{}' requires unknown '{required}'", topic.name)));
            }
        }
        for earlier in topic.practice {
            if earlier == topic.name {
                return Err(err(format!("topic '{}' cannot practice itself", topic.name)));
            }
            if !known.contains(&earlier.as_str()) {
                return Err(err(format!("earlier topic '{earlier}' is unknown")));
            }
        }
        requires.insert(topic.name.to_string(), topic.requires.to_vec());
        practice.insert(topic.name.to_string(), topic.practice.to_vec());
    }
    ensure_acyclic(&requires, "prerequisite")?;
    ensure_acyclic(&practice, "practice")
}

fn ensure_acyclic(edges: &BTreeMap<String, Vec<String>>, label: &str) -> Result<(), Error> {
    // 1 is on the current path, 2 is finished.
    let mut color: BTreeMap<&str, u8> = BTreeMap::new();
    for start in edges.keys() {
        let mut stack: Vec<(&str, usize)> = vec![(start.as_str(), 0)];
        if color.contains_key(start.as_str()) {
            continue;
        }
        color.insert(start, 1);
        while let Some((node, next)) = stack.pop() {
            let children = edges.get(node).map(Vec::as_slice).unwrap_or(&[]);
            match children.get(next) {
                Some(child) => {
                    stack.push((node, next + 1));
                    match color.get(child.as_str()) {
                        Some(1) => {
                            return Err(err(format!("{label} graph has a cycle at '{child}'")));
                        }
                        Some(_) => {}
                        None => {
                            color.insert(child, 1);
                            stack.push((child, 0));
                        }
                    }
                }
                None => {
                    color.insert(node, 2);
                }
            }
        }
    }
    Ok(())
}
