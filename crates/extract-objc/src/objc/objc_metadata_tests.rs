// codechi:test rit
//! The class-method flag is this file's own; constness and return types run the helpers it hands them to (zone
//! integration tests).

use super::test_support::map_all;
use super::ObjcExtractor;
use ::extract_base::tree_sitter::MetadataHooks;
use ::extract_base::tree_sitter::WalkSource;

// objc.ts isStatic: `/^\s*\+/` on the method's text.
#[test]
fn zut_class_methods_are_static() {
    let source = "@implementation W\n+ (void)make {}\n- (void)run {}\n@end\n";
    let flags = map_all(source, "method_definition", |n| ObjcExtractor.is_static_in(n, &WalkSource::utf8(source)));
    assert_eq!(flags, [Some(true), Some(false)]);
}

mod integration {
    use super::super::test_support::with_first;
    use super::super::ObjcExtractor;
    use ::extract_base::tree_sitter::MetadataHooks;
    use ::extract_base::tree_sitter::WalkSource;

    // objc.ts isConst: isConstDeclaration, a direct `const` qualifier.
    #[test]
    fn zit_const_declarations_are_constants() {
        for (source, expected) in [("static const int kMax = 3;\n", true), ("static int counter = 0;\n", false)] {
            assert_eq!(with_first(source, "declaration", |n| ObjcExtractor.is_const_in(n, &WalkSource::utf8(source))), expected, "{source}");
        }
    }

    // objc.ts getReturnType: the declared class.
    #[test]
    fn zit_return_type_is_the_declared_class() {
        let source = "@implementation W\n+ (Bar *)create { return 0; }\n@end\n";
        let found = with_first(source, "method_definition", |n| ObjcExtractor.return_type(n, &WalkSource::utf8(source)));
        assert_eq!(found.as_deref(), Some("Bar"));
    }
}
