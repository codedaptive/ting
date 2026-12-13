//! `java_field_chain_type`: the type a Java receiver chain of fields (`head.f1.f2`) ends on.

use crate::java_field_signature_type::java_field_signature_type;
use crate::java_field_type::java_field_type;
use crate::java_type_ref::java_type_ref;
use crate::jvm_local_receiver_type::jvm_local_receiver_type;
use crate::names_method_owner::names_method_owner;
use resolve_member_types::type_parameter_bound;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::NodeKind;

/// A head (a local or field, or `this.f`, `Outer.this.f`) and one to three fields after it (the fork's pattern).
const CHAIN: &str = r"^((?:\w+\.)?this\.\w+|[A-Za-z_$][\w$]*)((?:\.[a-zA-Z_$][\w$]*){1,3})$";

/// The class chain a receiver `head.f1[.f2[.f3]]` ends on (fork `javaReceiverDeclaredType`,
/// `name-matcher.ts:21787-21840`, its field hops): the head's type from its local declaration
/// (`jvm_local_receiver_type`) else as a field (`java_field_type`); then each hop's field, the Java field or constant
/// declared on the previous hop's type (`java_type_ref`, read with the previous field's file's imports), typed by its
/// signature. `Some(None)` as soon as a hop's type is a library one (the fork's `JAVA_EXTERNAL_TYPE`): no edge.
/// `None`, undecided, for no such chain, an untyped head, a head typed by a type parameter, or a hop with no field
/// (an inherited one).
///
/// Not ported: a pinned hop's exact owner match; a hop's field is matched by the type's chain without its package.
pub(crate) fn java_field_chain_type(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Option<String>> {
    let captures = cached_regex(CHAIN)?.captures(receiver)?;
    let head = captures.get(1)?.as_str();
    let segments = captures.get(2)?.as_str().split('.').filter(|s| !s.is_empty());
    let head_type = (!head.contains('.'))
        .then(|| jvm_local_receiver_type(head, r, ctx))
        .flatten()
        .or_else(|| java_field_type(head, r, ctx))?;
    let simple = head_type.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$');
    if simple && !names_method_owner(&head_type, ctx) && type_parameter_bound(&head_type, r, ctx).is_some() {
        return None;
    }
    let mut written = head_type;
    let mut file_path = r.file_path.clone();
    for segment in segments {
        let Some(chain) = java_type_ref(&written, &file_path, ctx) else {
            return Some(None);
        };
        let exact = format!("{chain}::{segment}");
        let tail = format!("::{exact}");
        let field = ctx.get_nodes_by_name(segment).into_iter().find(|n| {
            matches!(n.kind, NodeKind::Field | NodeKind::Constant)
                && n.language == Language::Java
                && (n.qualified_name == exact || n.qualified_name.ends_with(&tail))
        })?;
        written = java_field_signature_type(&field)?;
        file_path = field.file_path;
    }
    Some(java_type_ref(&written, &file_path, ctx))
}
