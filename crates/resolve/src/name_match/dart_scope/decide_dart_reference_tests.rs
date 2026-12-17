// codechi:test rit
//! Fork `import-resolver.ts:3192-3199`: a Dart directive's URI decided before name matching.

use super::decide_dart_reference::decide_dart_reference;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn decide_dart_reference_decides_directive_uris() {
    let mut ctx = context_of(vec![
        node("file_a", NodeKind::File, "a.dart", "lib/a.dart", "lib/a.dart", Language::Dart, 1),
        node("file_main", NodeKind::File, "main.dart", "lib/main.dart", "lib/main.dart", Language::Dart, 1),
    ]);
    ctx.add_file("pubspec.yaml", "name: app\n");
    ctx.add_file("lib/a.dart", "void run() {}\n");
    ctx.add_file("lib/main.dart", "import 'a.dart';\n");
    type Decision = Option<Option<(String, f64, ResolvedBy)>>;
    let rows: [(&str, &str, Language, Decision); 4] = [
        ("the one file", "a.dart", Language::Dart, Some(Some(("file_a".into(), 0.9, ResolvedBy::Import)))),
        ("the importing file itself", "main.dart", Language::Dart, Some(None)),
        ("an outside package", "package:flutter/material.dart", Language::Dart, Some(None)),
        ("not Dart", "a.dart", Language::Python, None),
    ];
    for (label, uri, language, expected) in rows {
        let r = uref("main", uri, EdgeKind::Imports.into(), "lib/main.dart", language, 1);
        let found = decide_dart_reference(&r, &ctx, &ExactNameMemo::default())
            .map(|d| d.map(|f| (f.target_node_id, f.confidence, f.resolved_by)));
        assert_eq!(found, expected, "{label}");
    }
}
