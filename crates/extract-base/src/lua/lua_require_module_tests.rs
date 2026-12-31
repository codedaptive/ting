// codechi:test zit
// Fork 4fdda779 languages/lua.ts: requireModule.
use super::lua_require_module::lua_require_module;
use super::parse_lua_tests::{first_of_kind, parse};
use crate::tree_sitter::WalkSource;

fn module_of(source: &str) -> Option<String> {
    let tree = parse(source);
    lua_require_module(first_of_kind(tree.root_node(), "function_call"), &WalkSource::utf8(source))
}

#[test]
fn zut_parenthesized_double_quoted_require() {
    assert_eq!(module_of("require(\"net.http\")").as_deref(), Some("net.http"));
}

#[test]
fn zut_unparenthesized_double_quoted_require() {
    assert_eq!(module_of("require \"net.http\"").as_deref(), Some("net.http"));
}

#[test]
fn zut_single_quoted_require() {
    assert_eq!(module_of("require('a')").as_deref(), Some("a"));
}

#[test]
fn zut_long_bracket_require_uses_string_content() {
    // The Lua grammar names the block-string content token `string_content`,
    // so the fork finds the bare contents before trying bracket stripping.
    assert_eq!(module_of("require [[x.y]]").as_deref(), Some("x.y"));
}

#[test]
fn zut_instance_path_require_uses_outer_field() {
    assert_eq!(module_of("require(script.Parent.Signal)").as_deref(), Some("Signal"));
}

#[test]
fn zut_dotted_callee_is_not_require() {
    assert_eq!(module_of("socket.connect(\"x\")"), None);
}

#[test]
fn zut_other_bare_callee_is_not_require() {
    assert_eq!(module_of("foo(\"x\")"), None);
}

#[test]
fn zut_require_without_arguments_has_no_module() {
    assert_eq!(module_of("require()"), None);
}

#[test]
fn zut_search_prefers_shallower_string_content() {
    assert_eq!(module_of("require({{\"deep\"}, \"shallow\"})").as_deref(), Some("shallow"));
}
