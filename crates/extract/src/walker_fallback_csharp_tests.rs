// codechi:test rit
//! C# walker fallback for files deferred by the kernel.

mod integration {
    use super::super::extract_file;
    use super::super::walker_fallback::walker_fallback;
    use ::extract_base::{ExtractCancel, KernelError};
    use ::shared::{ExtractionResult, Language, NodeKind};

    const CONDITIONAL_CLASS: &str = include_str!("../tests/extract/fixtures/defer_fallback/conditional_class.cs");
    const CONDITIONAL_METHOD: &str = include_str!("../tests/extract/fixtures/defer_fallback/conditional_method.cs");

    fn walk(path: &str, source: &str) -> ExtractionResult {
        let kernel = extract_file(path, source, Language::Csharp);
        assert!(matches!(kernel, Err(KernelError::Defer(_))), "kernel must defer {path}: {:?}", kernel.map(|r| r.nodes.len()));
        let result = walker_fallback(path, source, Language::Csharp, KernelError::Defer("defer: test".into()), &ExtractCancel::new());
        assert!(result.is_ok(), "deferred file must be walked: {result:?}");
        result.unwrap()
    }

    fn has_span(result: &ExtractionResult, kind: NodeKind, qualified: &str, start: u32, end: u32) -> bool {
        result.nodes.iter().any(|n| n.kind == kind && n.qualified_name == qualified && n.start_line == start && n.end_line == end)
    }

    // Fork golden: defer_fallback/conditional_class.cs.json.
    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_csharp_conditional_class() {
        let r = walk("conditional_class.cs", CONDITIONAL_CLASS);
        assert!(has_span(&r, NodeKind::Class, "Guard", 3, 8));
        assert!(has_span(&r, NodeKind::Method, "Guard::Guard", 6, 6));
        assert!(has_span(&r, NodeKind::Property, "Guard::Name", 7, 7));
    }

    // Fork golden: defer_fallback/conditional_method.cs.json.
    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_csharp_conditional_methods() {
        let r = walk("conditional_method.cs", CONDITIONAL_METHOD);
        assert!(has_span(&r, NodeKind::Class, "A.B::Guards", 4, 14));
        assert!(has_span(&r, NodeKind::Method, "A.B::Guards::Check", 7, 7));
        assert!(has_span(&r, NodeKind::Method, "A.B::Guards::Check", 9, 13));
    }
}
