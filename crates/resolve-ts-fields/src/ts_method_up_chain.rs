//! `ts_method_up_chain`: a TS/JS class's or interface's method, its own or the nearest supertype's.

use resolve_ts_declarations::is_ts_class_member;
use resolve_ts_declarations::TS_BASE_WALK_DEPTH;
use resolve_ts_declarations::ts_head_supertypes;
use crate::ts_named::TsNamed;
use crate::ts_named_type::ts_named_type;
use crate::ts_own_method::ts_own_method;
use resolve_base_model::context::ResolutionContext;
use resolve_base_resolver::JsImportResolver;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Node, NodeKind};

/// The method `name` of `cls`, `depth` classes up from the field's type, and whether the chain was complete: every
/// supertype found in the project or a package's (fork `tsMethodUpChain`, `name-matcher.ts:30600-30626`). `cls`'s own
/// method (`ts_own_method`) gives `(method, true)`. `(None, false)` when `cls` declares a property or field of that
/// name (a function-typed field is what the call calls, but no method to link), sits at `TS_BASE_WALK_DEPTH`, or has a
/// head whose `extends` part is not a name (`ts_head_supertypes` None). Otherwise each supertype its head writes,
/// `extends` before `implements`, is the class or interface `cls`'s file names by it (`ts_named_type`, `cls` itself
/// skipped): an `Outside` one is passed over and leaves the chain complete; one `Missing` or `cls` itself makes it
/// incomplete; the first method found up a supertype answers; a supertype whose own walk was incomplete makes the
/// chain incomplete. `(None, complete)` when no supertype has the method.
pub(crate) fn ts_method_up_chain(
    cls: &Node,
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
    depth: usize,
) -> (Option<Node>, bool) {
    if let Some(own) = ts_own_method(cls, name, ctx) {
        return (Some(own), true);
    }
    let property = ctx.get_nodes_in_file(&cls.file_path).iter().any(|n| {
        n.name == name && matches!(n.kind, NodeKind::Property | NodeKind::Field) && is_ts_class_member(n, cls)
    });
    if property || depth >= TS_BASE_WALK_DEPTH {
        return (None, false);
    }
    let Some(supertypes) = ts_head_supertypes(cls, ctx) else {
        return (None, false);
    };
    let mut complete = true;
    for written in &supertypes {
        match ts_named_type(written, cls, Some(&cls.id), r, ctx, imports) {
            TsNamed::Outside => {}
            TsNamed::Found(base) if base.id != cls.id => {
                let up = ts_method_up_chain(&base, name, r, ctx, imports, depth + 1);
                if up.0.is_some() {
                    return up;
                }
                complete &= up.1;
            }
            TsNamed::Found(_) | TsNamed::Missing => complete = false,
        }
    }
    (None, complete)
}
