// codechi:test rit
use super::objc_method_name::objc_method_name;
use super::test_support::{map_all, with_first};
use ::extract_base::tree_sitter::WalkSource;

// objc.ts extractObjcMethodName: no parameters is the bare keyword; with parameters every keyword takes a `:`.
#[test]
fn zut_selectors_join_keywords_with_colons() {
    let source = "@implementation W\n- (void)greet {}\n- (void)doThing:(id)x {}\n+ (void)doThing:(id)x with:(id)y {}\n@end\n";
    let names = map_all(source, "method_definition", |n| objc_method_name(n, &WalkSource::utf8(source)));
    assert_eq!(names, [Some("greet".to_string()), Some("doThing:".to_string()), Some("doThing:with:".to_string())]);
}

// objc.ts: a protocol's or interface's declaration is named the same way.
#[test]
fn zut_method_declarations_are_named_by_selector() {
    let source = "@protocol P\n- (void)load:(id)a from:(id)b;\n@end\n";
    assert_eq!(with_first(source, "method_declaration", |n| objc_method_name(n, &WalkSource::utf8(source))).as_deref(), Some("load:from:"));
}

// objc.ts: any other node has no selector.
#[test]
fn zut_other_nodes_have_no_selector() {
    let source = "int f(void) { return 0; }\n";
    assert_eq!(with_first(source, "function_definition", |n| objc_method_name(n, &WalkSource::utf8(source))), None);
}
