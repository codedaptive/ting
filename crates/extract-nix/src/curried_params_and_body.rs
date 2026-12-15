//! nix.ts:89-112 `getCurriedParamsAndBody`: the parameters of a curried lambda (`a: b: body`) and its final body.

use super::js_trimmed;
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// For each nested `function_expression`, the trimmed text before its body without the trailing `:` (empty ones
/// dropped), and the first body that is not itself a function expression.
pub(crate) fn curried_params_and_body<'a>(node: Node<'a>, source: &WalkSource<'_>) -> (Vec<String>, Option<Node<'a>>) {
    let mut params = Vec::new();
    let mut current = node;
    while current.kind() == "function_expression" && current.named_child_count() > 0 {
        let Some(body) = current.named_child(current.named_child_count() - 1) else {
            break;
        };
        let part = js_trimmed(&source[source.start_byte(current)..source.start_byte(body)]);
        let param = part.strip_suffix(':').map(js_trimmed).unwrap_or(part);
        if !param.is_empty() {
            params.push(param.to_owned());
        }
        if body.kind() != "function_expression" {
            return (params, Some(body));
        }
        current = body;
    }
    let body = current.named_child_count().checked_sub(1).and_then(|last| current.named_child(last));
    (params, body)
}
