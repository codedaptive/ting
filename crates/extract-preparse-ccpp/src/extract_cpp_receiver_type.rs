//! The class an out-of-line C++ method is defined on: the scopes its qualified id writes before its name, template
//! arguments dropped so `Box<T>::get` belongs to `Box` (c-cpp.ts `extractCppReceiverType` at 4fdda779).

use super::qualified_names::cpp_qualified_id_name;
use super::qualified_names::find_declarator_qualified_id;
use shared_text::trim_js_whitespace as js_trimmed;
use ::extract_base::cppmacro::methods::heads::strip_cpp_template_args;
use ::shared_text::is_js_whitespace;
use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

pub(super) fn extract_cpp_receiver_type(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let qid = find_declarator_qualified_id(node.child_by_field_name("declarator")?)?;
    let scopes = match cpp_qualified_id_name(qid) {
        // A specialization's arguments may write `::` but are no scope, so the scopes end where the name starts.
        Some(name) => {
            let scopes = source[source.start_byte(qid)..source.start_byte(name)].trim_end_matches(is_js_whitespace);
            // A `::` the parser supplied in recovery writes nothing: Metal's `vertex VertexOut vertexShader(…)`.
            if !scopes.ends_with("::") {
                return None;
            }
            scopes.to_string()
        }
        None => {
            let parts: Vec<&str> = js_trimmed(source.node_text(qid)).split("::").filter(|p| !p.is_empty()).collect();
            parts[..parts.len().saturating_sub(1)].join("::")
        }
    };
    let parts: Vec<&str> = scopes.split("::").filter(|p| !p.is_empty()).collect();
    if parts.is_empty() {
        return None;
    }
    Some(strip_cpp_template_args(&parts.join("::"))).filter(|receiver| !receiver.is_empty())
}
