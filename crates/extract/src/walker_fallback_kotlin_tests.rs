// codechi:test rit
//! Kotlin walker fallback on files the kernel defers, from fork 4fdda779. Fixtures are distilled from
//! michaelbull/kotlin-result (TryTest.kt, example Application.kt); expected nodes are the fork's.

mod integration {
    use super::super::extract_file;
    use super::super::walker_fallback::walker_fallback;
    use ::extract_base::{ExtractCancel, KernelError};
    use ::shared::{ExtractionResult, Language, NodeKind};

    const TRY_TEST: &str = include_str!("../tests/extract/fixtures/walker_kotlin_dart/TryTest.kt");
    const APPLICATION: &str = include_str!("../tests/extract/fixtures/walker_kotlin_dart/Application.kt");
    const BYTE_STRING: &str = include_str!("../tests/extract/fixtures/walker_kotlin_dart/ByteString.kt");

    /// The kernel must defer `source`; the walker fallback must then extract it.
    fn walk(path: &str, source: &str) -> ExtractionResult {
        let kernel = extract_file(path, source, Language::Kotlin);
        assert!(matches!(kernel, Err(KernelError::Defer(_))), "kernel must defer {path}: {:?}", kernel.map(|r| r.nodes.len()));
        let result = walker_fallback(path, source, Language::Kotlin, KernelError::Defer("defer: test".into()), &ExtractCancel::new());
        assert!(result.is_ok(), "deferred file must be walked: {result:?}");
        result.unwrap()
    }

    /// The (kind, start line, end line) of the node named `qualified`.
    fn span(result: &ExtractionResult, qualified: &str) -> (NodeKind, u32, u32) {
        let found = result.nodes.iter().find(|n| n.qualified_name == qualified);
        assert!(found.is_some(), "missing {qualified}: {:?}", result.nodes.iter().map(|n| &n.qualified_name).collect::<Vec<_>>());
        let n = found.unwrap();
        (n.kind, n.start_line, n.end_line)
    }

    // Fork DB, TryTest.kt: class TryTest 6, interface TryError 7-10, class TryError1 8-8 (a `data object`),
    // class TryFind 12-53, class TryFold 1162-1195 (its parenthesized `when` conditions make the kernel defer).
    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_kotlin_classes() {
        let r = walk("src/TryTest.kt", TRY_TEST);
        assert_eq!(span(&r, "com.example.result::TryTest"), (NodeKind::Class, 6, 49));
        assert_eq!(span(&r, "com.example.result::TryTest::TryError"), (NodeKind::Interface, 7, 10));
        assert_eq!(span(&r, "com.example.result::TryTest::TryError::TryError1"), (NodeKind::Class, 8, 8));
        assert_eq!(span(&r, "com.example.result::TryTest::TryFind"), (NodeKind::Class, 12, 26));
        assert_eq!(span(&r, "com.example.result::TryTest::TryFold"), (NodeKind::Class, 28, 48));
    }

    // Fork DB, TryTest.kt: methods returnsMatchingElement 14-24 and returnsFirstErrorIfErr 1177-1194, each from
    // its `@Test` line to its closing brace, the second around the parse error.
    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_kotlin_annotated_methods() {
        let r = walk("src/TryTest.kt", TRY_TEST);
        assert_eq!(span(&r, "com.example.result::TryTest::TryFind::returnsMatchingElement"), (NodeKind::Method, 15, 25));
        assert_eq!(span(&r, "com.example.result::TryTest::TryFold::returnsFirstErrorIfErr"), (NodeKind::Method, 30, 47));
    }

    // Fork kotlin.ts:92 kotlinPropertyKind: a property in a class body is a field.
    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_kotlin_class_property_is_a_field() {
        let r = walk("src/TryTest.kt", TRY_TEST);
        assert_eq!(span(&r, "com.example.result::TryTest::TryFind::limit"), (NodeKind::Field, 13, 13));
    }

    // Fork DB, Application.kt: function main 46-53; method exampleModule 55-58 as `Application::exampleModule`
    // (the receiver replaces the package); functions customerToResponse 109-109 and messageToResponse 111-132.
    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_kotlin_top_level_and_extension_functions() {
        let r = walk("example/Application.kt", APPLICATION);
        assert_eq!(span(&r, "com.example.app::main"), (NodeKind::Function, 6, 12));
        assert_eq!(span(&r, "Application::exampleModule"), (NodeKind::Method, 14, 16));
        assert_eq!(span(&r, "com.example.app::customerToResponse"), (NodeKind::Function, 18, 18));
        assert_eq!(span(&r, "com.example.app::messageToResponse"), (NodeKind::Function, 20, 28));
    }

    // Fork __tests__/kotlin-split-constructor-std-chain.test.ts:64: preParse joins the split constructor onto its
    // class header, so `hex` belongs to ByteString; the trailing-comma `when` (ByteString.kt:10, the fork's
    // Application.kt:111) makes the kernel defer.
    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_kotlin_pre_parse_reaches_the_walker() {
        let r = walk("src/commonMain/kotlin/okio/ByteString.kt", BYTE_STRING);
        assert_eq!(span(&r, "okio::ByteString::hex"), (NodeKind::Method, 6, 6));
    }
}
