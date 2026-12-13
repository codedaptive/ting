//! A C++ explicit operator call, `a.operator+(b)` / `p->operator+(b)` (f2b04c92 tree-sitter.ts:6024-6069, #1247).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// tree-sitter-cpp cannot parse an operator_name in field position, so the call carries `function: <receiver>` plus
/// an ERROR child wrapping the operator_name. None when the call has no such operator; otherwise
/// `<receiver>.operator<sym>`, the bare operator for `this`, or an empty name (emit nothing) for a receiver that is no
/// name or member chain (`(*it)`, a call result): a bare operator would guess among same-named operators.
pub(crate) fn cpp_operator_call_name(call: Node, func: Node, source: &WalkSource<'_>) -> Option<String> {
    let mut cursor = call.walk();
    let operator = call
        .named_children(&mut cursor)
        .filter(|c| c.kind() == "ERROR")
        .find_map(|error| {
            let mut inner = error.walk();
            let found = error.named_children(&mut inner).find(|c| c.kind() == "operator_name");
            found
        })?;
    let written = source.node_text(operator);
    // Call sites may space a symbolic name (`it.operator * ()`) where definitions index it compact (`operator*`);
    // the word forms (`operator new`) keep their space.
    let symbol = written.strip_prefix("operator").unwrap_or(written).trim();
    let operator_name = match symbol.chars().next() {
        Some(c) if !c.is_ascii_alphanumeric() && c != '_' && !c.is_whitespace() => {
            format!("operator{}", symbol.split_whitespace().collect::<String>())
        }
        _ => written.to_string(),
    };
    let receiver: String = source.node_text(func).replace("->", ".").split_whitespace().collect();
    let plain = receiver.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && receiver.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
    Some(match receiver.as_str() {
        "this" => operator_name,
        _ if plain => format!("{receiver}.{operator_name}"),
        _ => String::new(),
    })
}
