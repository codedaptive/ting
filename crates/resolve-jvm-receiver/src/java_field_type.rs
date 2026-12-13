//! `java_field_type`: a Java receiver's type as a field of the class around the call or of a class around that.

use crate::java_field_signature_type::java_field_signature_type;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// A word of `\w` characters.
fn word(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// The class a receiver names (`Outer` in `Outer.this.f`) and the field it names.
fn parts(receiver: &str) -> Option<(Option<&str>, &str)> {
    let segments: Vec<&str> = receiver.split('.').collect();
    let (outer, field) = match segments.as_slice() {
        [field] | ["this", field] => (None, *field),
        [outer, "this", field] if word(outer) => (Some(*outer), *field),
        _ => return None,
    };
    word(field).then_some((outer, field))
}

/// The declared type of the field `f`, `this.f` or `Outer.this.f` names (fork `javaEnclosingFieldType`,
/// `name-matcher.ts:21453-21481`): the field or constant node `<class>::f` of the Java class, interface or enum around
/// the call, else of each class around that, tightest first, since an inner class reads its outer classes' fields;
/// `Outer.this.f` reads only `Outer`. Its type is its signature's (`java_field_signature_type`). `None` when no class
/// there declares the field, or its type is a primitive.
pub(crate) fn java_field_type(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let (outer, name) = parts(receiver)?;
    let in_file = ctx.get_nodes_in_file(&r.file_path);
    let mut enclosing: Vec<&Node> = in_file
        .iter()
        .filter(|n| {
            matches!(n.kind, NodeKind::Class | NodeKind::Interface | NodeKind::Enum)
                && n.language == Language::Java
                && n.start_line <= r.line
                && n.end_line.max(n.start_line) >= r.line
        })
        .collect();
    enclosing.sort_by(|a, b| b.start_line.cmp(&a.start_line));
    for cls in enclosing {
        if outer.is_some_and(|o| cls.name != o) {
            continue;
        }
        let qualified = format!("{}::{name}", cls.qualified_name);
        let field = in_file.iter().find(|n| {
            matches!(n.kind, NodeKind::Field | NodeKind::Constant) && n.name == name && n.qualified_name == qualified
        });
        if let Some(field) = field {
            return java_field_signature_type(field);
        }
        if outer.is_some() {
            return None;
        }
    }
    None
}
