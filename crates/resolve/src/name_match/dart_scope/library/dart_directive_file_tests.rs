// codechi:test rit
//! Fork `dart-libraries.ts:550-553`: `dartDirectiveFile`.

use super::dart_directive_file::dart_directive_file;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

#[test]
fn dart_directive_file_names_the_one_project_file() {
    let mut ctx = MemoryContext::default();
    // A package counts once it holds an indexed .dart file.
    for (path, text) in [
        ("pkgs/tool/pubspec.yaml", "name: tool\n"),
        ("pkgs/tool/lib/t.dart", ""),
        ("a/pubspec.yaml", "name: repo\n"),
        ("a/lib/x.dart", ""),
        ("b/pubspec.yaml", "name: repo\n"),
        ("b/lib/x.dart", ""),
    ] {
        ctx.add_file(path, text);
    }
    let rows: [(&str, &str, Option<&str>); 6] = [
        ("app/main.dart", "package:tool/src/t.dart", Some("pkgs/tool/lib/src/t.dart")),
        ("lib/src/style/url.dart", "../utils.dart", Some("lib/src/utils.dart")),
        ("lib/a.dart", "dart:async", None),
        ("app/main.dart", "package:flutter/material.dart", None),
        ("a.dart", "../b.dart", None),
        ("app/main.dart", "package:repo/x.dart", None),
    ];
    for (from, uri, expected) in rows {
        let found = dart_directive_file(from, uri, &ctx, &ExactNameMemo::default());
        assert_eq!(found.as_deref(), expected, "{from} {uri}");
    }
}
