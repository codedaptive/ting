// codechi:test rit
use super::objc_return_type::objc_return_type;
use super::test_support::{map_all, with_first};
use ::extract_base::tree_sitter::WalkSource;

// objc.ts extractObjcReturnType: the first type identifier that is no qualifier, when it is a class name.
#[test]
fn zut_return_types_skip_qualifiers_and_non_class_types() {
    let source = "@implementation F\n+ (Bar *)create { return 0; }\n+ (nullable Bar *)maybe { return 0; }\n+ (__kindof Baz *)kind { return 0; }\n- (void)run {}\n- (id)object { return 0; }\n+ (instancetype)shared { return 0; }\n- (int)count { return 0; }\n@end\n";
    let types = map_all(source, "method_definition", |n| objc_return_type(n, &WalkSource::utf8(source)));
    let expected = [Some("Bar"), Some("Bar"), Some("Baz"), None, None, None, None];
    assert_eq!(types.iter().map(Option::as_deref).collect::<Vec<_>>(), expected);
}

// objc.ts: a method declaration is read too; any other node has no return type here.
#[test]
fn zut_declarations_are_read_and_functions_are_not() {
    let source = "@interface A\n- (NSString *)title;\n@end\nNSString *f(void) { return 0; }\n";
    assert_eq!(with_first(source, "method_declaration", |n| objc_return_type(n, &WalkSource::utf8(source))).as_deref(), Some("NSString"));
    assert_eq!(with_first(source, "function_definition", |n| objc_return_type(n, &WalkSource::utf8(source))), None);
}
