// codechi:test zit
// Fork 4fdda779 languages/luau.ts: getSignature includes the return type when present.
use super::luau_signature::luau_signature;
use super::parse_luau_tests::{first_of_kind, parse};
use crate::tree_sitter::WalkSource;

fn signature_of(source: &str) -> Option<String> {
    let tree = parse(source);
    luau_signature(first_of_kind(tree.root_node(), "function_declaration"), &WalkSource::utf8(source))
}

#[test]
fn zut_typed_signature_includes_return_type() {
    let source = "function configure(opts: { debug: boolean }): boolean\n\treturn opts.debug\nend";
    assert_eq!(signature_of(source).as_deref(), Some("(opts: { debug: boolean }): boolean"));
}

#[test]
fn zut_typed_signature_without_return_type_keeps_only_parameters() {
    // The grammar's function body is optional; an empty body contributes no named block.
    assert_eq!(signature_of("function f(x: number) end").as_deref(), Some("(x: number)"));
}

#[test]
fn zut_nonempty_body_is_not_a_return_type() {
    assert_eq!(signature_of("function f(x: number) return x end").as_deref(), Some("(x: number)"));
}
