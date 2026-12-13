//! A Dart `import` URI, from real extraction through the public resolver: it binds the file node of the one project
//! file it names (relative or `package:`), at 0.9 by import, never a same-named file elsewhere; a package outside the
//! project binds nothing.

use crate::support::e2e::{at, Graph};
use ::shared_model::{EdgeKind, NodeKind};

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_dart_import_uri_targets_the_exact_project_file", || {
        let graph = Graph::index_with_imports(&[
            ("pubspec.yaml", "name: path\n"),
            ("lib/test.dart", "bool isTest() => true;\n"),
            ("lib/src/utils.dart", "bool isAlphabetic(int char) => true;\n"),
            ("test/utils.dart", "void expectEquals(Object a, Object b) {}\n"),
            ("lib/src/internal_style.dart", "abstract class InternalStyle {}\n"),
            ("lib/src/style/url.dart", "import '../internal_style.dart';\nimport '../utils.dart';\nclass UrlStyle extends InternalStyle {}\n"),
            ("test/windows_test.dart", "import 'package:path/src/utils.dart';\nimport 'package:test/test.dart';\nimport 'utils.dart';\nvoid main() {}\n"),
        ]);
        let rows = [
            ("lib/src/style/url.dart", 1),
            ("lib/src/style/url.dart", 2),
            ("test/windows_test.dart", 1),
            ("test/windows_test.dart", 2),
            ("test/windows_test.dart", 3),
        ];
        let actual = rows.map(|(file, line)| (file, line, at(&graph, file, line, &[EdgeKind::Imports])));
        assert_eq!(actual, [
            ("lib/src/style/url.dart", 1, vec![("lib/src/style/url.dart", NodeKind::File, EdgeKind::Imports, "lib/src/internal_style.dart", "lib/src/internal_style.dart", NodeKind::File, Some(0.9), Some("import"))]),
            ("lib/src/style/url.dart", 2, vec![("lib/src/style/url.dart", NodeKind::File, EdgeKind::Imports, "lib/src/utils.dart", "lib/src/utils.dart", NodeKind::File, Some(0.9), Some("import"))]),
            ("test/windows_test.dart", 1, vec![("test/windows_test.dart", NodeKind::File, EdgeKind::Imports, "lib/src/utils.dart", "lib/src/utils.dart", NodeKind::File, Some(0.9), Some("import"))]),
            ("test/windows_test.dart", 2, vec![]),
            ("test/windows_test.dart", 3, vec![("test/windows_test.dart", NodeKind::File, EdgeKind::Imports, "test/utils.dart", "test/utils.dart", NodeKind::File, Some(0.9), Some("import"))]),
        ]);
    }),
];
