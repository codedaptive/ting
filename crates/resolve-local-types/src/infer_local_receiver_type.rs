//! `infer_local_receiver_type`: a receiver's type from its declaration in the function around the call (or, for a
//! call outside any function, the lines above it).

use crate::infer_local_receiver_evidence::infer_local_receiver_evidence;
use resolve_member_types::php_property_type;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;

/// The nearest Swift, Rust, Python, JS-family (TypeScript, JavaScript, TSX, JSX), Objective-C, CFML, Dart, Lua, Luau,
/// Go, Pascal, PHP, C# or Ruby receiver type (fork `inferLocalReceiverType`; for Go only its pattern scan, the scope
/// reader's steps being `infer_go_local_receiver`'s), bounded to the enclosing function (a component-scoped CFML receiver to
/// the whole file) and preserving pattern order. A PHP receiver `this->prop` is the property's type
/// (`php_property_type`, name-matcher.ts:23503-23521). Rust's shared call
/// path also keeps the declaration's evidence line so an unread shadow cannot borrow another binding's project type.
pub fn infer_local_receiver_type(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    if r.language == Language::Php {
        if let Some(property) = receiver.strip_prefix("this->").filter(|p| !p.is_empty()) {
            return php_property_type(property, r, ctx);
        }
    }
    infer_local_receiver_evidence(receiver, r, ctx).map(|(name, _)| name)
}
