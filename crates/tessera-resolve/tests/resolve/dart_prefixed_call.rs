//! A Dart call through an import prefix, from real extraction through the public resolver: `path.normalize(…)` and
//! `path.Context(…)` reach the declarations the imported library exports, at 0.9 by import.

use crate::support::e2e::{at, Graph};
use ::shared_model::{EdgeKind, NodeKind};

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_dart_prefixed_call_resolves_exported_top_level_declarations", || {
        let graph = Graph::index_with_imports(&[
            ("pubspec.yaml", "name: path\n"),
            ("lib/path.dart", "export 'src/context.dart';\nimport 'src/context.dart';\nfinal Context context = Context();\nString normalize(String path) => context.normalize(path);\n"),
            ("lib/src/context.dart", "class Context { Context({String? current}); String normalize(String path) => path; }\n"),
            ("test/url_test.dart", "import 'package:path/path.dart' as path;\nvoid main() {\n  final context = path.Context(current: 'x');\n  path.normalize('a');\n}\n"),
        ]);
        let kinds = [EdgeKind::Calls, EdgeKind::Instantiates];
        let actual = [3, 4].map(|line| (line, at(&graph, "test/url_test.dart", line, &kinds)));
        assert_eq!(actual, [
            (3, vec![("main", NodeKind::Function, EdgeKind::Instantiates, "lib/src/context.dart", "Context", NodeKind::Class, Some(0.9), Some("import"))]),
            (4, vec![("main", NodeKind::Function, EdgeKind::Calls, "lib/path.dart", "normalize", NodeKind::Function, Some(0.9), Some("import"))]),
        ]);
    }),
];
