//! `lua_alias_target`: where a bare Lua call through a `local` alias goes.

use crate::lua_alias_expr::lua_alias_expr;
use crate::lua_local_decl::lua_local_decl;
use crate::lua_memo::LuaMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

/// A bare Lua call through a `local` alias, followed to what the alias names (fork `luaAliasTarget`,
/// name-matcher.ts:2514-2533): `local splitn = require("kong.tools.string").splitn` reaches the module's `splitn`,
/// `local select_listener = utils.select_listener` the same through `local utils = require …`, and `local fmt =
/// string.format` or `local type = type` the standard library's. `Some(Some(_))` links the target at 0.9 by import;
/// `Some(None)` is no edge (the alias names nothing in the project); `None` when the call is not through such an alias
/// (`lua_local_decl` finds no `local` of its name, or `lua_alias_expr` reads no alias in it).
pub(crate) fn lua_alias_target(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &LuaMemo,
) -> Option<Option<ResolvedRef>> {
    let decl = lua_local_decl(&r.reference_name, &r.file_path, r.line, ctx)?;
    let written = decl.signature.as_deref().unwrap_or("");
    let target = lua_alias_expr(written, &decl.file_path, decl.start_line, &decl.name, ctx, memo, 0)?;
    Some(target.map(|t| ResolvedRef::new(r, &t.id, 0.9, ResolvedBy::Import)))
}
