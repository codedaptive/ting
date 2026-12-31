// codechi:test rit
//! Fork `dart-libraries.ts:761-767`: `dartPrefixSees`.

use super::dart_prefix_sees::dart_prefix_sees;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

const FILES: [(&str, &str); 4] = [
    ("pubspec.yaml", "name: app\n"),
    ("lib/main.dart", "import 'tool.dart' as t;\nimport 'other.dart';\n"),
    ("lib/tool.dart", ""),
    ("lib/other.dart", ""),
];

fn sees(prefix: &str, decl: &str, name: &str) -> bool {
    let mut ctx = MemoryContext::default();
    for (path, text) in FILES {
        ctx.add_file(path, text);
    }
    dart_prefix_sees("lib/main.dart", prefix, decl, name, &ctx, &ExactNameMemo::default())
}

#[test]
fn dart_a_prefix_sees_only_its_imports_public_names() {
    assert!(sees("t", "lib/tool.dart", "Report"));
    assert!(!sees("t", "lib/other.dart", "Report"));
    assert!(!sees("t", "lib/tool.dart", "_Report"));
}

#[test]
fn dart_a_prefix_no_import_has_sees_everything() {
    assert!(sees("q", "lib/other.dart", "Report"));
}
