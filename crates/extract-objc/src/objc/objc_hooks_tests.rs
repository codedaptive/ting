// codechi:test rit
//! Every hook here hands its node to another file or crate (preparse, names, wrappers, typedef kinds), so these run
//! them for real (zone integration tests).

mod integration {
    use super::super::test_support::with_first;
    use super::super::ObjcExtractor;
    use ::extract_base::tree_sitter::LanguageHooks;
    use ::extract_base::tree_sitter::WalkSource;
    use ::shared::NodeKind;

    // objc.ts preParse: a lone macro above `@interface` is blanked in place.
    #[test]
    fn zit_pre_parse_blanks_lone_macros_above_directives() {
        let source = "NS_ASSUME_NONNULL_BEGIN\n@interface A\n@end\n";
        assert_eq!(ObjcExtractor.pre_parse(source, "A.h"), format!("{}\n@interface A\n@end\n", " ".repeat(23)));
    }

    // objc.ts resolveName: a method by its selector, else an unnamed type by its declaration's first variable.
    #[test]
    fn zit_resolve_name_reads_selectors_then_unnamed_type_variables() {
        let method = "@implementation W\n- (void)a:(id)x b:(id)y {}\n@end\n";
        let name = with_first(method, "method_definition", |n| ObjcExtractor.resolve_name(n, &WalkSource::utf8(method)));
        assert_eq!(name.as_deref(), Some("a:b:"));
        let unnamed = "static struct { int hits; } cache;\n";
        let name = with_first(unnamed, "struct_specifier", |n| ObjcExtractor.resolve_name(n, &WalkSource::utf8(unnamed)));
        assert_eq!(name.as_deref(), Some("cache"));
    }

    // objc.ts getDeclarationWrapper: a struct defined in a declaration's type is wrapped by that declaration.
    #[test]
    fn zit_declaration_wrapper_is_the_defining_declaration() {
        let source = "static struct { int hits; } cache;\n";
        let wrapper = with_first(source, "struct_specifier", |n| ObjcExtractor.declaration_wrapper(n).map(|w| w.kind()));
        assert_eq!(wrapper, Some("declaration"));
    }

    // objc.ts resolveTypeAliasKind: a typedef with a body becomes that enum, struct or union.
    #[test]
    fn zit_type_alias_kind_reads_the_defined_body() {
        for (source, kind) in [
            ("typedef enum { A } E;\n", Some(NodeKind::Enum)),
            ("typedef struct { int x; } S;\n", Some(NodeKind::Struct)),
            ("typedef union { int x; } U;\n", Some(NodeKind::Union)),
            ("typedef struct S T;\n", None),
        ] {
            assert_eq!(with_first(source, "type_definition", |n| ObjcExtractor.type_alias_kind(n, &WalkSource::utf8(source))), kind, "{source}");
        }
    }
}
