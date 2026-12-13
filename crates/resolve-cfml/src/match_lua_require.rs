//! `match_lua_require`: a Lua `require` names a module file, or nothing.

use resolve_lua::LuaMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// A Lua or Luau `imports` reference (fork `isLuaRequireRef`, import-resolver.ts:1945-1947): `None` when the reference
/// is not one; `Some(answer)` when it is, the answer being the file node of the module file `require` loads, at 0.9 by
/// import (`LuaMemo::require_file_node`, fork import-resolver.ts:3370-3377), or nothing. It never falls to the symbol
/// strategies (fork index.ts:2070-2077): the require's leaf would match the local it is assigned to.
pub fn match_lua_require(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &LuaMemo,
) -> Option<Option<ResolvedRef>> {
    if !matches!(r.language, Language::Lua | Language::Luau) || r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports)
    {
        return None;
    }
    let file = memo.require_file_node(&r.reference_name, &r.file_path, ctx);
    Some(file.map(|f| ResolvedRef::new(r, &f.id, 0.9, ResolvedBy::Import)))
}
