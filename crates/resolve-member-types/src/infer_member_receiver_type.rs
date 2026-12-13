//! `infer_member_receiver_type`: a receiver's type as a member of the class around the call.

use resolve_receiver_patterns::binds_name_itself;
use crate::is_member_class_kind::is_member_class_kind;
use crate::member_type_through_hierarchy::member_type_through_hierarchy;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;
use ::shared::NodeKind;

/// The type `receiver` (a `this.`/`self.` prefix aside) has as a field or property of the innermost
/// class around the call, or of a supertype (`member_type_through_hierarchy`; fork
/// `inferMemberReceiverType`): Swift's `var cache: ImageCache!` types `cache.` and `self.cache.`.
/// `None` when no class holds the call, the class and its supertypes declare no such member, or the
/// calling function binds the name itself.
pub fn infer_member_receiver_type(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let name = receiver
        .strip_prefix("this.")
        .or_else(|| receiver.strip_prefix("self."))
        .unwrap_or(receiver);
    let identifier = name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !identifier {
        return None;
    }
    let in_file = ctx.shared_nodes_in_file(&r.file_path);
    let (cls, func) = innermost_class_and_function(&in_file, r);
    let found = member_type_through_hierarchy(cls?, name, ctx)?;
    match func {
        Some(f) if binds_name_itself(f, name, ctx) => None,
        _ => Some(found),
    }
}

/// The innermost member class and the innermost method or function of `r`'s language whose lines
/// hold `r`'s line: of those spanning it, the one starting last, the later in `nodes` on a tie.
fn innermost_class_and_function<'a>(
    nodes: &'a [Node],
    r: &UnresolvedRef,
) -> (Option<&'a Node>, Option<&'a Node>) {
    let mut cls: Option<&Node> = None;
    let mut func: Option<&Node> = None;
    for n in nodes {
        if n.language != r.language || n.start_line > r.line || n.end_line < r.line {
            continue;
        }
        if is_member_class_kind(n.kind) {
            if cls.is_none_or(|c| n.start_line >= c.start_line) {
                cls = Some(n);
            }
        } else if matches!(n.kind, NodeKind::Method | NodeKind::Function)
            && func.is_none_or(|f| n.start_line >= f.start_line)
        {
            func = Some(n);
        }
    }
    (cls, func)
}
