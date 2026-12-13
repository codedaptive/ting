//! C++ discovery/extraction -> index/resolve -> Store: lexical, base, qualified and using type lookup.

use crate::promoted_rits::fixture;

use ::shared_model::{EdgeKind, Node, NodeKind, ReferenceKind};
use fixture::Indexed;

fn typed(index: &Indexed, file: &str, qualified: &str, kind: NodeKind) -> Node {
    let found: Vec<_> = index.store.nodes_by_file(file).unwrap().into_iter()
        .filter(|node| node.qualified_name == qualified && node.kind == kind)
        .collect();
    assert_eq!(found.len(), 1, "one extracted {kind} {qualified}: {found:?}");
    found.into_iter().next().unwrap()
}

fn assert_type(index: &Indexed, holder: &Node, written: &str, target: &Node) {
    let edges: Vec<_> = index.store.edges_out(&holder.id, &[EdgeKind::References]).unwrap()
        .into_iter().filter(|edge| edge.metadata.as_ref().is_some_and(|meta| meta["refName"] == written))
        .collect();
    assert_eq!(edges.len(), 1, "one persisted {written} from {}: {edges:?}", holder.qualified_name);
    assert_eq!(edges[0].target, target.id);
    let metadata = edges[0].metadata.as_ref().unwrap();
    assert_eq!(metadata["resolvedBy"], "qualified-name");
    assert_eq!(metadata["confidence"], 0.9);
}

fn assert_external_base(index: &Indexed, holder: &Node, base: &str) {
    let refs = index.store.references_from_nodes(&[&holder.id], &[ReferenceKind::Edge(EdgeKind::Extends)]).unwrap();
    assert!(refs.iter().any(|reference| reference.reference_name == base), "actual external base {base}: {refs:?}");
    assert!(index.store.edges_out(&holder.id, &[EdgeKind::Extends]).unwrap().is_empty());
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_cpp_declared_type_scope_class_bases_continue_to_outer_namespace", || {
        let index = Indexed::new("cpp-scope-bases-15831", &[("doctest.hpp", "namespace doctest {\nclass String {};\nstruct ContextOptions {};\nstruct TestRunStats {};\nstruct CurrentTestCaseStats {};\nnamespace detail {\nstruct Timer {};\nstruct ContextState : ContextOptions, TestRunStats, CurrentTestCaseStats {\n    Timer t;\n    String s;\n};\n}\n}\n")]);
        let holder = typed(&index, "doctest.hpp", "doctest::detail::ContextState", NodeKind::Struct);
        let mut bases: Vec<_> = index.store.edges_out(&holder.id, &[EdgeKind::Extends]).unwrap().into_iter()
            .map(|edge| index.store.node_by_id(&edge.target).unwrap().unwrap().qualified_name).collect();
        bases.sort();
        assert_eq!(bases, ["doctest::ContextOptions", "doctest::CurrentTestCaseStats", "doctest::TestRunStats"]);
        let timer = typed(&index, "doctest.hpp", "doctest::detail::Timer", NodeKind::Struct);
        let string = typed(&index, "doctest.hpp", "doctest::String", NodeKind::Class);
        assert_type(&index, &holder, "Timer", &timer);
        assert_type(&index, &holder, "String", &string);
    }),
    ("rit_cpp_declared_type_scope_missing_external_base_does_not_stop_lookup", || {
        let index = Indexed::new("cpp-scope-external-15831", &[("doctest.hpp", "namespace doctest {\nclass XmlWriter {};\nclass String {};\nstruct JUnitReporter : public IReporter {\n    XmlWriter xml;\n    String s;\n};\n}\n")]);
        let holder = typed(&index, "doctest.hpp", "doctest::JUnitReporter", NodeKind::Struct);
        assert_external_base(&index, &holder, "IReporter");
        let xml = typed(&index, "doctest.hpp", "doctest::XmlWriter", NodeKind::Class);
        let string = typed(&index, "doctest.hpp", "doctest::String", NodeKind::Class);
        assert_type(&index, &holder, "XmlWriter", &xml);
        assert_type(&index, &holder, "String", &string);
    }),
    ("rit_cpp_declared_type_scope_qualified_enum_reaches_namespace_enum", || {
        let index = Indexed::new("cpp-scope-enum-15831", &[("doctest.hpp", "namespace doctest {\nnamespace assertType { enum Enum { Value }; }\nstruct AssertData {\n    assertType::Enum m_at;\n};\n}\n")]);
        let holder = typed(&index, "doctest.hpp", "doctest::AssertData", NodeKind::Struct);
        let target = typed(&index, "doctest.hpp", "doctest::assertType::Enum", NodeKind::Enum);
        assert_type(&index, &holder, "assertType::Enum", &target);
    }),
    ("rit_cpp_declared_type_scope_struct_beats_real_variable_namesake", || {
        let index = Indexed::new("cpp-scope-kind-15831", &[("doctest.hpp", "namespace doctest {\nnamespace detail {\nstruct TestCase {};\nint TestCase;\n}\nstruct ContextOptions {\n    detail::TestCase *currentTest;\n};\n}\n")]);
        let holder = typed(&index, "doctest.hpp", "doctest::ContextOptions", NodeKind::Struct);
        let target = typed(&index, "doctest.hpp", "doctest::detail::TestCase", NodeKind::Struct);
        let decoy = typed(&index, "doctest.hpp", "doctest::detail::TestCase", NodeKind::Variable);
        assert_ne!(target.id, decoy.id);
        assert_type(&index, &holder, "detail::TestCase", &target);
    }),
    ("rit_cpp_declared_type_scope_conditional_alias_uses_nearest_else_declaration", || {
        let index = Indexed::new("cpp-scope-alias-15831", &[("doctest.hpp", "namespace timer_large_integer {\n#if X\nusing type = int;\n#else\nusing type = long;\n#endif\n}\nusing ticks_t = timer_large_integer::type;\n")]);
        let holder = typed(&index, "doctest.hpp", "ticks_t", NodeKind::TypeAlias);
        let mut alternatives: Vec<_> = index.store.nodes_by_file("doctest.hpp").unwrap().into_iter()
            .filter(|node| node.kind == NodeKind::TypeAlias && node.qualified_name == "timer_large_integer::type")
            .collect();
        alternatives.sort_by_key(|node| node.start_line);
        assert_eq!(alternatives.iter().map(|node| node.start_line).collect::<Vec<_>>(), [3, 5]);
        assert_type(&index, &holder, "timer_large_integer::type", &alternatives[1]);
    }),
    // The fork's three rows for hiredis at 4fdda779;
    // redis vendors the same Qt pair. Fixtures retain the unresolved QObject base, not Qt itself.
    ("rit_cpp_declared_type_scope_qt_members_reach_project_types_in_both_layouts", || {
        for prefix in ["", "deps/hiredis/"] {
            let async_file = format!("{prefix}async.h");
            let adapter_file = format!("{prefix}adapters/qt.h");
            let example_file = format!("{prefix}examples/example-qt.h");
            let index = Indexed::new("cpp-scope-qt-15831", &[
                (&async_file, "struct redisAsyncContext { int state; };\n"),
                (&adapter_file, "#include \"../async.h\"\nclass RedisQtAdapter : public QObject {\n    redisAsyncContext *m_ctx;\n};\n"),
                (&example_file, "#include <adapters/qt.h>\nclass ExampleQt : public QObject {\n    redisAsyncContext *m_ctx;\n    RedisQtAdapter m_adapter;\n};\n"),
            ]);
            let example = typed(&index, &example_file, "ExampleQt", NodeKind::Class);
            let adapter = typed(&index, &adapter_file, "RedisQtAdapter", NodeKind::Class);
            let context = typed(&index, &async_file, "redisAsyncContext", NodeKind::Struct);
            assert_external_base(&index, &example, "QObject");
            assert_external_base(&index, &adapter, "QObject");
            assert_type(&index, &example, "RedisQtAdapter", &adapter);
            assert_type(&index, &example, "redisAsyncContext", &context);
            assert_type(&index, &adapter, "redisAsyncContext", &context);
        }
    }),
    ("rit_cpp_declared_type_scope_prior_using_beats_global_type_namesake", || {
        let index = Indexed::new("cpp-scope-using-15831", &[("using.hpp", "namespace lib { struct T {}; }\nstruct T {};\nusing lib::T;\nstruct S {\n    T *p;\n};\n")]);
        let holder = typed(&index, "using.hpp", "S", NodeKind::Struct);
        let target = typed(&index, "using.hpp", "lib::T", NodeKind::Struct);
        let decoy = typed(&index, "using.hpp", "T", NodeKind::Struct);
        assert_ne!(target.id, decoy.id);
        assert_type(&index, &holder, "T", &target);
    }),
];
