// codechi:test rit
//! Dart walker fallback on files the kernel defers (an unnamed `library;` is a parse error to the grammar), from
//! fork 4fdda779. Fixtures are distilled from dart-lang/path (lib/path.dart, lib/src/context.dart,
//! test/io_test.dart); expected nodes are the fork's.

mod integration {
    use super::super::extract_file;
    use super::super::walker_fallback::walker_fallback;
    use ::extract_base::{ExtractCancel, KernelError};
    use ::shared::{ExtractionResult, Language, NodeKind};

    const CONTEXT: &str = include_str!("../tests/extract/fixtures/walker_kotlin_dart/context.dart");
    const IO_TEST: &str = include_str!("../tests/extract/fixtures/walker_kotlin_dart/io_test.dart");

    /// The kernel must defer `source`; the walker fallback must then extract it.
    fn walk(path: &str, source: &str) -> ExtractionResult {
        let kernel = extract_file(path, source, Language::Dart);
        assert!(matches!(kernel, Err(KernelError::Defer(_))), "kernel must defer {path}: {:?}", kernel.map(|r| r.nodes.len()));
        let result = walker_fallback(path, source, Language::Dart, KernelError::Defer("defer: test".into()), &ExtractCancel::new());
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

    /// The (name, line) of every import node, in source order.
    fn imports(result: &ExtractionResult) -> Vec<(&str, u32)> {
        result.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| (n.name.as_str(), n.start_line)).collect()
    }

    // Fork DB, lib/src/context.dart: class Context 18-1111, from its `class` line, not its doc comment.
    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_dart_class() {
        let r = walk("lib/src/context.dart", CONTEXT);
        assert_eq!(span(&r, "Context"), (NodeKind::Class, 12, 29));
    }

    // Fork DB, lib/src/context.dart: named constructors `_internal` 48-48 (its signature line; the initializer
    // list is not in the span) and `_` 52-52 are methods; instance fields mint no node (kernel/src/dart.rs:20-23).
    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_dart_named_constructors() {
        let r = walk("lib/src/context.dart", CONTEXT);
        assert_eq!(span(&r, "Context::_internal"), (NodeKind::Method, 14, 14));
        assert_eq!(span(&r, "Context::_"), (NodeKind::Method, 18, 18));
        assert!(!r.nodes.iter().any(|n| n.name == "style" || n.name == "_current"));
    }

    // Fork DB, lib/src/context.dart: getter `current` 62-62 and method `basename` 129-129 are methods.
    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_dart_methods() {
        let r = walk("lib/src/context.dart", CONTEXT);
        assert_eq!(span(&r, "Context::current"), (NodeKind::Method, 26, 26));
        assert_eq!(span(&r, "Context::basename"), (NodeKind::Method, 28, 28));
    }

    // Fork DB, lib/path.dart and lib/src/context.dart: imports named by their URI; `createInternal` a function.
    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_dart_imports_and_top_level_function() {
        let r = walk("lib/src/context.dart", CONTEXT);
        assert_eq!(imports(&r), [("dart:math", 5), ("style.dart", 7)]);
        assert_eq!(span(&r, "createInternal"), (NodeKind::Function, 9, 9));
    }

    // Fork DB, test/io_test.dart: imports dart:io 8, package:path/path.dart 10, package:test/test.dart 11;
    // function main 13-105, after `@TestOn('vm')` on the library directive.
    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_dart_annotated_library_imports_and_main() {
        let r = walk("test/io_test.dart", IO_TEST);
        assert_eq!(imports(&r), [("dart:io", 4), ("package:path/path.dart", 6), ("package:test/test.dart", 7)]);
        assert_eq!(span(&r, "main"), (NodeKind::Function, 9, 16));
    }
}
