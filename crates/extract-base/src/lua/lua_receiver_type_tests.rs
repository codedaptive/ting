// codechi:test zit
// Fork 4fdda779 languages/lua.ts: getReceiverType.
use super::lua_receiver_type::lua_receiver_type;
use super::parse_lua_tests::{first_of_kind, parse};
use crate::tree_sitter::WalkSource;

fn receiver_of(source: &str) -> Option<String> {
    let tree = parse(source);
    lua_receiver_type(first_of_kind(tree.root_node(), "function_declaration"), &WalkSource::utf8(source))
}

#[test]
fn zut_dotted_function_has_table_receiver() {
    assert_eq!(receiver_of("function M.connect() end").as_deref(), Some("M"));
}

#[test]
fn zut_colon_method_has_table_receiver() {
    assert_eq!(receiver_of("function M:send() end").as_deref(), Some("M"));
}

#[test]
fn zut_nested_dotted_function_has_full_receiver() {
    assert_eq!(receiver_of("function a.b.c() end").as_deref(), Some("a.b"));
}

#[test]
fn zut_global_bare_function_has_no_receiver() {
    assert_eq!(receiver_of("function f() end"), None);
}

#[test]
fn zut_local_bare_function_has_no_receiver() {
    assert_eq!(receiver_of("local function f() end"), None);
}
