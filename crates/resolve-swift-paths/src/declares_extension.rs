//! `declares_extension`: does a class declaration open with `extension`?

use std::sync::OnceLock;

use regex::Regex;

use crate::blank_string_literals::blank_string_literals;
use crate::head_text::head_text;
use shared_model::Node;

/// Whether the class_declaration at `node`'s position opens with `extension` (its first declaration keyword, past
/// attributes and modifiers), read from the file's lines.
pub fn declares_extension(lines: &[String], node: &Node) -> bool {
    static KEYWORD: OnceLock<Regex> = OnceLock::new();
    let keyword = KEYWORD.get_or_init(|| {
        Regex::new(r"(?-u:\b)(extension|class|struct|enum|actor|protocol)(?-u:\b)")
            .expect("the keyword pattern is a valid regex")
    });
    let head = blank_string_literals(&head_text(lines, node, 4));
    keyword
        .captures(&head)
        .is_some_and(|c| &c[1] == "extension")
}
