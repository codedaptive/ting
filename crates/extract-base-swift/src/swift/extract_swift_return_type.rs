//! Find the type positionally: Swift labels both the function name and its return type `name`.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;
use extract_base_syntax::is_js_whitespace;
use regex::Regex;
use std::sync::LazyLock;

pub(super) fn extract_swift_return_type(node: Node, source: &WalkSource<'_>) -> Option<String> {
    static GENERICS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap_or_else(|err| panic!("invalid Swift generics regex: {err}")));
    static NAME: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^[A-Za-z_][A-Za-z_0-9]*$").unwrap_or_else(|err| panic!("invalid Swift return name regex: {err}"))
    });
    let mut seen_name = false;
    for child in node.named_children(&mut node.walk()) {
        if child.kind() == "simple_identifier" && !seen_name {
            seen_name = true;
            continue;
        }
        if !seen_name {
            continue;
        }
        if child.kind() == "function_body" {
            return None;
        }
        let ty = match child.kind() {
            "user_type" => Some(child),
            "optional_type" => child.named_children(&mut child.walk()).find(|c| c.kind() == "user_type"),
            _ => None,
        };
        if let Some(ty) = ty {
            // Drop generic arguments before choosing the last dotted member type.
            let name = GENERICS.replace_all(source.node_text(ty).trim_matches(is_js_whitespace), "");
            let last = name.rsplit('.').next()?.trim_matches(is_js_whitespace);
            return (last != "Void" && NAME.is_match(last)).then(|| last.to_string());
        }
    }
    None
}
