//! `SwiftTypes::declared_supertypes`: the supertypes a type's own declaration names.

use std::sync::OnceLock;

use regex::Regex;

use resolve_swift_paths::blank_string_literals;
use resolve_swift_paths::strip_generic_args;
use resolve_swift_paths::head_text;
use crate::swift_types::SwiftTypes;
use shared_model::Node;

fn clause() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r"(?-u:\b)(?:class|struct|enum|actor|protocol|extension)\s+[A-Za-z_][A-Za-z0-9_.]*\s*(?:<[^{}]*?>)?\s*:\s*([^{]*?)\s*(?:(?-u:\b)where(?-u:\b)[^{]*)?\{",
        )
        .expect("the inheritance-clause pattern is a valid regex")
    })
}

fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

impl SwiftTypes<'_> {
    /// The supertypes a Swift type node's own declaration names: `View`, `Sendable` for
    /// `struct HomeView: View, Sendable {`. Generic arguments and a qualifier are dropped (`Kit.Runner` is `Runner`).
    pub fn declared_supertypes(&self, node: &Node) -> Vec<String> {
        if let Some(hit) = self.memo.clauses.get(&node.id) {
            return hit;
        }
        let names = self
            .lines_of(&node.file_path)
            .map_or_else(Vec::new, |lines| {
                let head = blank_string_literals(&head_text(&lines, node, 6));
                clause().captures(&head).map_or_else(Vec::new, |c| {
                    c[1].split(',')
                        .map(|part| {
                            let bare = strip_generic_args(part);
                            bare.trim()
                                .rsplit('.')
                                .next()
                                .unwrap_or("")
                                .trim()
                                .to_string()
                        })
                        .filter(|name| is_identifier(name))
                        .collect()
                })
            });
        self.memo.clauses.put(node.id.clone(), names)
    }
}
