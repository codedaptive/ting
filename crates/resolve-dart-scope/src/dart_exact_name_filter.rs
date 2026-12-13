//! `dart_exact_name_filter`: the candidates a Dart reference may keep in exact-name matching.

use std::cell::OnceCell;

use crate::dart_hierarchy_at::dart_hierarchy_at;
use crate::dart_import_prefix_of::dart_import_prefix_of;
use crate::dart_member_depth::dart_member_depth;
use crate::is_dart_constructor::is_dart_constructor;
use crate::is_dart_member::is_dart_member;
use crate::is_dart_private_of_another_library::is_dart_private_of_another_library;
use crate::is_dart_top_level_visible::is_dart_top_level_visible;
use crate::is_dart_type_ref::is_dart_type_ref;
use crate::is_dart_type_ref::is_dart_type_value;
use crate::is_plain_dart_call::is_plain_dart_call;
use crate::is_receiver_less_dart_call::is_receiver_less_dart_call;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;

/// The Dart branches of the fork's `matchByExactName` filter (`name-matcher.ts:14596-14604`): `None` for a reference
/// in another language, else a predicate that keeps a candidate when it returns true. Every Dart reference drops a
/// named constructor (`is_dart_constructor`, 14601: Dart reaches one only through its class) and another library's
/// `_name` (`is_dart_private_of_another_library`, 14604). A receiver-less bare call (`dartBare`, 14551) also drops a
/// type member (`is_dart_member`, 14596) and a value a type holds (`is_dart_type_value`, 14602) whose owner is not in
/// the hierarchy around the call (`dart_member_depth`: outside any class, no member at all). A bare call and a plain
/// type name (`is_dart_type_ref`, 14553) drop a library's top-level declaration its library cannot see, through the
/// type name's import prefix when it has one (`is_dart_top_level_visible`, `dart_import_prefix_of`; 14554, 14603).
/// The call's receiver, the type name's prefix and the hierarchy are read at most once per reference, and only when
/// a candidate asks; files are read through `memo`, once per resolver.
pub fn dart_exact_name_filter<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    memo: &'a ExactNameMemo,
) -> Option<Box<dyn Fn(&Node) -> bool + 'a>> {
    if r.language != Language::Dart {
        return None;
    }
    let plain_call = is_plain_dart_call(r);
    let type_ref = is_dart_type_ref(r);
    let receiver_less = OnceCell::new();
    let prefix = OnceCell::new();
    let hierarchy = OnceCell::new();
    Some(Box::new(move |n: &Node| {
        let bare = || plain_call && *receiver_less.get_or_init(|| is_receiver_less_dart_call(r, ctx, memo));
        let out_of_scope = || dart_member_depth(n, hierarchy.get_or_init(|| dart_hierarchy_at(r, ctx)), ctx).is_none();
        let scoped = is_dart_member(n) || is_dart_type_value(n);
        let visible = || {
            let prefix = prefix.get_or_init(|| if type_ref { dart_import_prefix_of(r, ctx, memo) } else { None });
            is_dart_top_level_visible(n, r, prefix.as_deref(), ctx, memo)
        };
        !(scoped && bare() && out_of_scope())
            && !is_dart_constructor(n, ctx, memo)
            && !((type_ref || bare()) && !visible())
            && !is_dart_private_of_another_library(n, r, ctx, memo)
    }))
}
