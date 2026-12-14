use extract_base::tree_sitter::receiver_call_name;
use super::{with_syntax, find_text};

use ::shared_model::Language;
use extract_base::tree_sitter::WalkSource;


/// The name of the call of `kind` written as `call`, whose callee's first named child is its receiver and whose
/// method is the `property` / `field` (else the second named child, a Kotlin or Swift suffix read to its name).
pub(super) fn name_of(grammar: &str, language: Language, source: &str, kind: &str, call: &str) -> String {
    let mut name = None;
    with_syntax(grammar, source, |root| {
        let node = find_text(root, kind, call, source).expect("the fixture writes the call");
        let func = node
            .child_by_field_name("function")
            .or_else(|| node.named_child(0))
            .expect("the call has a callee");
        let receiver = func.named_child(0).expect("the callee has a receiver");
        let property = func
            .child_by_field_name("property")
            .or_else(|| func.child_by_field_name("field"))
            .or_else(|| func.named_child(1))
            .expect("the callee names a method");
        let method = match property.kind() {
            "navigation_suffix" => property.named_child(property.named_child_count() - 1).expect("a suffix name"),
            _ => property,
        };
        name = Some(receiver_call_name(
            receiver,
            func,
            &source[method.byte_range()],
            &WalkSource::utf8(source),
            language,
        ));
    });
    name.expect("the fixture parsed")
}
