// codechi:test rit
//! Python fallback: fork 4fdda779 languages/python.ts:4-87 and tree-sitter.ts:1047-1067,
//! 1706-1715, 2096-2164, 2253-2272, 2341-2418, 2742-2797, 2812-2875,
//! 4201-4233, 4862-4904, 4935-4973, 5282-5310 and 5912-5917, 6617-6624.

mod integration {
    use crate::{extract_file, extract_language_source, walker_fallback::walker_fallback};
    use ::extract_base::{ExtractCancel, KernelError};
    use ::shared::{EdgeKind, ExtractionResult, Language, NodeKind, ReferenceKind};

    const PATH: &str = "sample.py";
    const SOURCE: &str = "\
\"\"\"Module guide.\"\"\"
import os
from pkg.mod import x

value = 42

class Worker:
    def run(self, item):
        return item

    @staticmethod
    def identity(value):
        return value

def combine(a, b) -> int:
    \"\"\"Combine values.\"\"\"
    return helper(a, b)

def broken(:
";

    #[test]
    fn zit_walker_fallback_python_deferred_file() {
        let kernel = extract_file(PATH, SOURCE, Language::Python);
        assert!(matches!(kernel, Err(KernelError::Defer(_))), "kernel must defer: {kernel:?}");
        let result = walker_fallback(
            PATH, SOURCE, Language::Python, KernelError::Defer("defer: test".into()), &ExtractCancel::new(),
        );
        assert!(result.is_ok(), "deferred Python must be walked: {result:?}");
        let result = result.unwrap();

        for (kind, name, qualified, start, end, signature) in [
            (NodeKind::File, "sample.py", "sample.py", 1, 20, None),
            (NodeKind::Import, "os", "os", 2, 2, Some("import os")),
            (NodeKind::Import, "pkg.mod", "pkg.mod", 3, 3, Some("from pkg.mod import x")),
            (NodeKind::Variable, "value", "value", 5, 5, Some("= 42")),
            (NodeKind::Class, "Worker", "Worker", 7, 13, None),
            (NodeKind::Method, "run", "Worker::run", 8, 9, Some("(self, item)")),
            (NodeKind::Method, "identity", "Worker::identity", 12, 13, Some("(value)")),
            (NodeKind::Function, "combine", "combine", 15, 17, Some("(a, b) -> int")),
        ] {
            let nodes: Vec<_> = result.nodes.iter().filter(|n| n.kind == kind && n.qualified_name == qualified).collect();
            assert_eq!(nodes.len(), 1, "expected one {kind:?} {qualified}: {:?}", result.nodes);
            let node = nodes[0];
            assert_eq!((node.name.as_str(), node.start_line, node.end_line, node.signature.as_deref()), (name, start, end, signature));
        }

        let node = |qualified: &str| result.nodes.iter().find(|n| n.qualified_name == qualified).unwrap();
        assert_eq!(node("sample.py").docstring.as_deref(), Some("Module guide."));
        assert_eq!(node("combine").docstring.as_deref(), Some("Combine values."));
        for qualified in ["Worker", "Worker::run", "combine"] {
            assert_eq!(node(qualified).language, Language::Python, "{qualified}");
        }
        assert_eq!(node("Worker::identity").is_static, Some(true));
        for (parent, child) in [
            ("sample.py", "os"), ("sample.py", "pkg.mod"), ("sample.py", "value"),
            ("sample.py", "Worker"), ("Worker", "Worker::run"),
            ("Worker", "Worker::identity"), ("sample.py", "combine"),
        ] {
            assert!(result.edges.iter().any(|e| e.kind == EdgeKind::Contains && e.source == node(parent).id && e.target == node(child).id), "missing contains {parent} -> {child}");
        }
        for (parent, name, kind, line, column) in [
            ("sample.py", "os", EdgeKind::Imports, 2, 7),
            ("sample.py", "pkg.mod", EdgeKind::Imports, 3, 0),
            ("sample.py", "x", EdgeKind::Imports, 3, 20),
            ("combine", "helper", EdgeKind::Calls, 17, 11),
        ] {
            assert!(result.unresolved_references.iter().any(|r| r.from_node_id == node(parent).id && r.reference_name == name && r.reference_kind == ReferenceKind::Edge(kind) && r.line == line && r.column == column), "missing {kind:?} {name} at {line}:{column}: {:?}", result.unresolved_references);
        }
    }

    /// `updated_at` is the wall clock at extraction, so two runs agree only once it is zeroed.
    fn timeless(result: Result<ExtractionResult, KernelError>) -> ExtractionResult {
        let mut result = result.unwrap();
        result.nodes.iter_mut().for_each(|n| n.updated_at = 0);
        result
    }

    #[test]
    fn zit_walker_fallback_python_public_entry() {
        let public = timeless(extract_language_source(PATH, SOURCE, Language::Python));
        let walked = timeless(walker_fallback(
            PATH, SOURCE, Language::Python, KernelError::Defer("defer: test".into()), &ExtractCancel::new(),
        ));
        assert!(public.nodes.iter().any(|n| n.kind == NodeKind::Function && n.qualified_name == "combine"), "public entry must walk deferred Python: {:?}", public.nodes);
        assert_eq!(public.nodes, walked.nodes);
        assert_eq!(public.edges, walked.edges);
        assert_eq!(public.unresolved_references, walked.unresolved_references);
        assert_eq!(public.errors, walked.errors);
    }
}
