// codechi:test zit
// Fork 4fdda779 languages/lua.ts: getSignature returns the parameters text.
use super::lua_signature::lua_signature;
use super::parse_lua_tests::{first_of_kind, parse};
use crate::tree_sitter::WalkSource;

fn signature_of(source: &str) -> Option<String> {
    let tree = parse(source);
    lua_signature(first_of_kind(tree.root_node(), "function_declaration"), &WalkSource::utf8(source))
}

#[test]
fn zut_signature_preserves_parameter_text() {
    assert_eq!(signature_of("function configure(opts) return opts end").as_deref(), Some("(opts)"));
}

#[test]
fn zut_signature_includes_empty_parentheses() {
    assert_eq!(signature_of("function f() end").as_deref(), Some("()"));
}
