//! `match_lua_bare_call`: a bare Lua call decided before any name match.

use crate::lua_alias_target::lua_alias_target;
use crate::lua_global_functions::LUA_GLOBAL_FUNCTIONS;
use crate::lua_memo::LuaMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

/// A Lua or Luau call whose name is one plain name (`^[A-Za-z_]\w*$`, ASCII), as the fork's name matcher decides it
/// first (name-matcher.ts:32682-32691): through a `local` alias, what `lua_alias_target` answers (an edge or no edge);
/// else a name in `LUA_GLOBAL_FUNCTIONS` is Lua's, no edge, unless the calling file declares a function of that name
/// (telescope's `ipairs` method on a linked list is not what `for _, v in ipairs(…)` calls). `Some(answer)` decides;
/// `None` leaves the call to the other steps.
pub fn match_lua_bare_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &LuaMemo,
) -> Option<Option<ResolvedRef>> {
    if !matches!(r.language, Language::Lua | Language::Luau)
        || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)
        || !resolve_base_text::is_ascii_identifier(&r.reference_name)
    {
        return None;
    }
    if let Some(answer) = lua_alias_target(r, ctx, memo) {
        return Some(answer);
    }
    let own = || ctx.shared_nodes_in_file(&r.file_path).iter().any(|n| n.name == r.reference_name && n.kind == NodeKind::Function);
    (LUA_GLOBAL_FUNCTIONS.contains(&r.reference_name.as_str()) && !own()).then_some(None)
}
