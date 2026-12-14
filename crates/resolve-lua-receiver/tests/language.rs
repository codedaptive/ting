use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_lua_receiver::LuaResolver, &[Language::Lua, Language::Luau], resolve_context_memory::graph);
}
