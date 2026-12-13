//! `is_swift_call_target`: can a Swift call written this way mean this node?

use crate::is_swift_member_kind::is_swift_member_kind;
use crate::is_swift_target_visible::is_swift_target_visible;
use crate::owner_of::owner_of;
use crate::swift_call::SwiftCall;
use crate::swift_call_kind::SwiftCallKind;
use crate::swift_decl_of::swift_decl_of;
use crate::swift_declares_label::swift_declares_label;
use crate::swift_type_closure::swift_type_closure;
use ::resolve_base::context::ResolutionContext;
use resolve_member_types::infer_member_receiver_type;
use resolve_receiver_words::shares_receiver_word;
use resolve_swift_builtins::is_swift_std_method_name;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;
use ::shared::NodeKind;

/// The capitalized type a chained receiver written `name` or `self.name` has as a member of the class around the call
/// (fork `isSwiftCallTarget`'s `inferMemberReceiverType` reading); `None` for any other receiver.
fn typed_property(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let name = receiver.strip_prefix("self.").unwrap_or(receiver);
    let plain = name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !plain {
        return None;
    }
    infer_member_receiver_type(receiver, r, ctx)
        .filter(|t| t.starts_with(|c: char| c.is_ascii_uppercase()))
}

/// Whether a Swift call written as `call` (`read_swift_call`) at `r` can mean `n` (fork `isSwiftCallTarget`).
///
/// Another file's global `let`/`var` is subscripted, never called (Charts' `min(a, b)` went to a playground's
/// `let min`), and a test target's or playground's declarations are seen only from inside it. A free function is
/// reached bare, or through a chain on a capitalized receiver. A member reached bare or through `self.` belongs to a
/// type around the call or to what it inherits or conforms to; through `super.` to the latter only. A member reached
/// down a chain: of what the link before constructs, when it does; else it keeps its match unless its name is one the
/// standard types all carry (`axis.entries.removeAll()` is the array's), when the receiver must name its owner, the
/// owner must be an outside type the project only extends, or the call must give a label the member declares. A
/// receiver the type around the call declares as a typed property (`var cache: ImageCache!`, `typed_property`) is that
/// type: the member must be of it or of what it inherits, so `self.cache.imageCachedType(…)` is ImageCache's, not a
/// test subclass's override.
pub(crate) fn is_swift_call_target(
    n: &Node,
    call: &SwiftCall,
    hierarchy: &[(String, usize)],
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    let value = matches!(n.kind, NodeKind::Constant | NodeKind::Variable);
    if value && n.file_path != r.file_path && !call.subscript {
        return false;
    }
    if !is_swift_target_visible(&n.file_path, &r.file_path) {
        return false;
    }
    let owner = owner_of(n);
    if !is_swift_member_kind(n.kind) && !(owner.is_some() && value) {
        if n.kind != NodeKind::Function {
            return true;
        }
        let capitalized = call.receiver.starts_with(|c: char| c.is_ascii_uppercase());
        return call.kind == SwiftCallKind::Bare
            || owner.is_some()
            || (call.kind == SwiftCallKind::Chained && capitalized);
    }
    let Some(owner) = owner else {
        return true;
    };
    if call.kind == SwiftCallKind::Chained {
        if let Some(made) = &call.constructed {
            let is_function = ctx
                .get_nodes_by_name(made)
                .iter()
                .any(|f| f.kind == NodeKind::Function);
            if !is_function {
                return swift_type_closure(made, ctx).iter().any(|t| t == owner);
            }
        }
        if let Some(typed) = typed_property(&call.receiver, r, ctx) {
            return swift_type_closure(&typed, ctx).iter().any(|t| t == owner);
        }
        if !is_swift_std_method_name(&n.name) {
            return true;
        }
        let last = call.receiver.rsplit('.').next().unwrap_or("");
        return (!call.receiver.is_empty() && shares_receiver_word(last, n))
            || !swift_decl_of(owner, ctx).1
            || swift_declares_label(n, &call.label, ctx);
    }
    hierarchy
        .iter()
        .find(|(t, _)| t == owner)
        .is_some_and(|(_, depth)| call.kind != SwiftCallKind::OnSuper || *depth > 0)
}
