//! Real Dart extraction joined with the public resolver's typed chain-link dispatch.
//! These are five Dart chain-link cases, not fabricated graphs.

use crate::support::e2e::Graph;
use ::shared_model::{Edge, EdgeKind, NodeKind, ReferenceKind};

fn calls_at<'a>(graph: &'a Graph, file: &str, line: u32) -> Vec<&'a Edge> {
    graph
        .all_edges()
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Calls && edge.line == Some(line))
        .filter(|edge| {
            graph
                .nodes()
                .iter()
                .any(|node| node.id == edge.source && node.file_path == file)
        })
        .collect()
}

fn assert_method(graph: &Graph, file: &str, line: u32, target_file: &str, qualified: &str) {
    let calls = calls_at(graph, file, line);
    assert_eq!(
        calls.len(),
        1,
        "one typed chain call at {file}:{line}; edges {:?}; failed {:?}",
        graph.edges(),
        graph.failed()
    );
    let target = graph
        .nodes()
        .iter()
        .find(|node| node.id == calls[0].target)
        .expect("extracted target exists");
    assert_eq!(
        (
            target.file_path.as_str(),
            target.qualified_name.as_str(),
            target.kind
        ),
        (target_file, qualified, NodeKind::Method)
    );
    let metadata = calls[0].metadata.as_ref().expect("resolved edge metadata");
    assert_eq!(
        metadata.get("confidence").and_then(|value| value.as_f64()),
        Some(0.85)
    );
    assert_eq!(
        metadata.get("resolvedBy").and_then(|value| value.as_str()),
        Some("instance-method")
    );
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_dart_chain_extraction_and_resolver_follow_a_nullable_prefixed_parameter", || {
        let graph = Graph::index_with_imports(&[
            ("lib/context.dart", "class Context {\n  bool equals(String a, String b) => a == b;\n}\n"),
            ("lib/use.dart", "import 'context.dart' as p;\nbool check(p.Context? context, String a, String b) {\n  return context!.equals(a, b);\n}\n"),
        ]);
        assert_method(
            &graph,
            "lib/use.dart",
            3,
            "lib/context.dart",
            "Context::equals",
        );
    }),
    ("rit_dart_chain_extraction_and_resolver_follow_a_prefixed_final_factory_result", || {
        let graph = Graph::index_with_imports(&[
            ("lib/context.dart", "class Context {\n  String join(String a, String b) => a + b;\n}\n"),
            ("lib/path.dart", "import 'context.dart';\nfinal context = createInternal();\nContext createInternal() => Context();\n"),
            ("lib/use.dart", "import 'path.dart' as path;\nString run(String a, String b) {\n  return path.context.join(a, b);\n}\n"),
        ]);
        assert_method(
            &graph,
            "lib/use.dart",
            3,
            "lib/context.dart",
            "Context::join",
        );
    }),
    ("rit_dart_chain_extraction_and_resolver_follow_a_prefixed_static_constant", || {
        let graph = Graph::index_with_imports(&[
            ("lib/path.dart", "class Style {\n  const Style();\n  static const Style posix = Style();\n  String toString() => 'posix';\n}\n"),
            ("lib/use.dart", "import 'path.dart' as path;\nString run() {\n  return path.Style.posix.toString();\n}\n"),
        ]);
        assert_method(
            &graph,
            "lib/use.dart",
            3,
            "lib/path.dart",
            "Style::toString",
        );
    }),
    ("rit_dart_chain_extraction_and_resolver_follow_an_enclosing_members_return_type", || {
        let graph = Graph::index_with_imports(&[
            ("lib/parsed_path.dart", "class ParsedPath {\n  String extension(int level) => '';\n}\n"),
            ("lib/context.dart", "import 'parsed_path.dart';\nclass Context {\n  ParsedPath _parse(String path) => ParsedPath();\n  String extension(String path, int level) {\n    return _parse(path).extension(level);\n  }\n}\n"),
        ]);
        let calls = calls_at(&graph, "lib/context.dart", 5);
        let extensions: Vec<_> = calls
            .iter()
            .filter(|edge| {
                graph
                    .nodes()
                    .iter()
                    .any(|node| node.id == edge.target && node.name == "extension")
            })
            .collect();
        assert_eq!(
            extensions.len(),
            1,
            "one extension target; edges {:?}; failed {:?}",
            graph.edges(),
            graph.failed()
        );
        let target = graph
            .nodes()
            .iter()
            .find(|node| node.id == extensions[0].target)
            .expect("extracted target");
        assert_eq!(
            (
                target.file_path.as_str(),
                target.qualified_name.as_str(),
                target.kind
            ),
            (
                "lib/parsed_path.dart",
                "ParsedPath::extension",
                NodeKind::Method
            )
        );
        let metadata = extensions[0]
            .metadata
            .as_ref()
            .expect("resolved edge metadata");
        assert_eq!(
            metadata.get("confidence").and_then(|value| value.as_f64()),
            Some(0.85)
        );
        assert_eq!(
            metadata.get("resolvedBy").and_then(|value| value.as_str()),
            Some("instance-method")
        );
    }),
    ("rit_dart_chain_extraction_and_resolver_refuse_a_nameless_type_despite_a_method_namesake", || {
        let graph = Graph::index_with_imports(&[
            ("lib/other.dart", "class Other {\n  Other withPassword(Object value) => this;\n}\n"),
            ("lib/use.dart", "import 'other.dart';\nvoid run(Object e, Object p) {\n  LoginState().withEmail(e).withPassword(p);\n}\n"),
        ]);
        assert!(!graph.nodes().iter().any(|node| node.name == "LoginState"));
        assert_eq!(graph.named("withPassword"), ["method Other::withPassword"]);
        assert!(
            calls_at(&graph, "lib/use.dart", 3).is_empty(),
            "untyped chain must not link a namesake: {:?}",
            graph.edges()
        );
        let references: Vec<_> = graph
            .failed()
            .iter()
            .filter(|reference| {
                reference.file_path == "lib/use.dart"
                    && reference.line == 3
                    && reference.reference_name == "withPassword"
                    && reference.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
            })
            .collect();
        assert_eq!(
            references.len(),
            1,
            "the extractor supplied the refused last chain call: {:?}",
            graph.failed()
        );
    }),
];
