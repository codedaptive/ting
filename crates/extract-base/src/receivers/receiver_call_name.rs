//! A member call on a receiver that is not a plain name, by language (f2b04c92 tree-sitter.ts:6133-6386).

use crate::receivers::{call_result_name, is_js_member_chain, is_word_name, rust_receiver_chain, swift_unwrapped_text, ts_js_receiver_name};
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

/// A receiver chain the resolver can type is kept with the method; any other keeps the bare method name. An empty
/// name emits nothing.
pub fn receiver_call_name(receiver: Node, func: Node, method: &str, source: &WalkSource<'_>, language: Language) -> String {
    let compact = |n: Node| -> String { source.node_text(n).split_whitespace().collect() };
    let call_result = receiver.kind() == "call_expression";
    match language {
        Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx => {
            ts_js_receiver_name(receiver, func, method, source, language)
        }
        // `self.method()` keeps `self.` so the resolver reads the owner (#1585, #1861); a chain of fields and calls
        // keeps the chain (#2836); an associated-function result is re-encoded.
        Language::Rust if receiver.kind() == "self" => format!("self.{method}"),
        Language::Rust => match rust_receiver_chain(receiver, source) {
            Some(chain) => format!("{chain}.{method}"),
            None if call_result => call_result_name(receiver, method, source, language),
            None => method.to_string(),
        },
        Language::C | Language::Cpp | Language::Kotlin | Language::Swift | Language::Go | Language::Scala if call_result => {
            call_result_name(receiver, method, source, language)
        }
        // `target.conn.Exec()`: a two-hop field chain resolves through the struct's field types (#1276).
        Language::Go if receiver.kind() == "selector_expression" && is_go_two_hop(&compact(receiver)) => {
            format!("{}.{method}", compact(receiver))
        }
        // `engine.pump.drain()`, `this.engine.drain()`, `a?.b?.c()`: up to four segments are typed segment by segment.
        Language::Kotlin if receiver.kind() == "navigation_expression" => {
            let chain = compact(receiver).replace("?.", ".");
            match is_kotlin_chain(&chain) {
                true => format!("{chain}.{method}"),
                false => method.to_string(),
            }
        }
        // `API.PackageController.GetRoute.query(on:)`: a path of capitalized types; a prefix operator on its head is
        // no part of it.
        Language::Swift if receiver.kind() == "navigation_expression" => {
            let path: String = swift_unwrapped_text(receiver, *source).split_whitespace().collect();
            match is_swift_type_path(&path) {
                true => format!("{path}.{method}"),
                false => method.to_string(),
            }
        }
        Language::Python => python_receiver_name(receiver, method, source),
        _ => method.to_string(),
    }
}

/// `d.setdefault(k, []).append(v)` keeps its inner callee, an unnameable inner callee (`arr[0]().run()`) emits
/// nothing (#1683, #1748); an attribute chain or subscript keeps its text so the ref never resolves by bare name (#66).
fn python_receiver_name(receiver: Node, method: &str, source: &WalkSource<'_>) -> String {
    if receiver.kind() == "call" {
        let inner: String = receiver
            .child_by_field_name("function")
            .map_or_else(String::new, |f| source.node_text(f).split_whitespace().collect());
        return match is_js_member_chain(&inner, 0) {
            true => format!("{inner}().{method}"),
            false => String::new(),
        };
    }
    let text = source.node_text(receiver).split_whitespace().collect::<Vec<_>>().join(" ");
    match text.is_empty() {
        true => method.to_string(),
        false => format!("{text}.{method}"),
    }
}

/// `/^[A-Za-z_]\w*\.[A-Za-z_]\w*$/`.
fn is_go_two_hop(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() == 2 && parts.iter().all(|p| is_word_name(p))
}

/// KOTLIN_RECEIVER_CHAIN (tree-sitter.ts:460): `this` or a name, then one to three more names.
fn is_kotlin_chain(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    (2..=4).contains(&parts.len()) && parts.iter().all(|p| is_word_name(p))
}

/// SWIFT_TYPE_PATH_RECEIVER (tree-sitter.ts:498): two or more capitalized segments, not rooted at `Self`.
fn is_swift_type_path(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() >= 2
        && parts[0] != "Self"
        && parts
            .iter()
            .all(|p| p.starts_with(|c: char| c.is_ascii_uppercase()) && is_word_name(p))
}
