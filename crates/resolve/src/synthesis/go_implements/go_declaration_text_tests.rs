// codechi:test rit
//! Fork 4fdda779 callback-synthesizer.ts:1024-1028 (`goDeclarationText`).

use super::go_declaration_text::go_declaration_text;
use ::resolve_base::test_support::{disk_context, node};
use ::shared::{Language, NodeKind};

#[test]
fn zut_go_declaration_text() {
    let ctx = disk_context(&[
        ("a.go", "package a\n\ntype Cache[K comparable,\n\tV any] struct {\n\tm map[K]V\n}\n".to_string()),
        ("crlf.go", "type A = B\r\ntype C D\r\n".to_string()),
    ]);
    let rows = [
        ("a.go", 3, "type Cache[K comparable,\n\tV any] struct {\n\tm map[K]V"),
        ("a.go", 1, "package a\n\ntype Cache[K comparable,"),
        ("a.go", 6, "}\n"),
        ("a.go", 9, ""),
        ("crlf.go", 1, "type A = B\ntype C D\n"),
        ("missing.go", 1, ""),
    ];
    for (file, line, want) in rows {
        let n = node("t", NodeKind::Struct, "T", "T", file, Language::Go, line);
        assert_eq!(go_declaration_text(&n, &ctx), want, "{file}:{line}");
    }
}
