//! Receiver and scope decisions for Lua.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, Searches};
use shared_model::Language;
use crate::split_lua_method_ref::split_lua_method_ref;
/// Select the searches used by Lua references.
pub struct LuaResolver;

impl LanguageResolver for LuaResolver {
    fn allows_fuzzy(&self) -> bool { true }

    fn languages(&self) -> &[Language] {
        &[Language::Lua, Language::Luau]
    }

    fn receiver(&self, r: &UnresolvedRef, _: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        resolve_receiver::on_member(search, split_lua_method_ref(&r.reference_name), true)
    }

    fn library(&self, owner: &str, method: &str, r: &UnresolvedRef, candidate: &shared_model::Node) -> bool {
        resolve_lua::is_lua_library_call(owner, method, r, candidate)
    }
}
