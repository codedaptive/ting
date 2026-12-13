//! `cpp_macro_method_head`: the expanded head a macro-defined C++ method carries as its signature.

use shared_model::{Node, NodeKind};

/// The signature of the method `n` when it is the expanded definition a macro gives it, which writes
/// `Class::name(`: `inline const FileDescriptor* Descriptor::file() const` for protobuf's
/// `PROTOBUF_DEFINE_ACCESSOR(Descriptor, file, const FileDescriptor*)`, whose source spells neither the return type
/// nor the parameters. `None` for any other node (fork `cppMacroMethodHead`, name-matcher.ts:17204-17208).
pub(crate) fn cpp_macro_method_head(n: &Node) -> Option<&str> {
    let signature = n.signature.as_deref().filter(|s| n.kind == NodeKind::Method && !s.is_empty())?;
    let pattern = format!(r"::\s*{}\s*\(", regex::escape(&n.name));
    regex::Regex::new(&pattern).ok()?.is_match(signature).then_some(signature)
}
