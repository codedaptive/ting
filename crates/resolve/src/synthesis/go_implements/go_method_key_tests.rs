// codechi:test rit
//! Fork 4fdda779 callback-synthesizer.ts:880-894 (`GO_EXPORTED_NAME`, `goMethodKey`).

use super::go_method_key;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_go_method_key() {
    // (name, file, key); `Ä` is an upper-case letter (Lu), `ǅ` a title-case one (Lt), so unexported.
    let rows = [
        ("Read", "pkg/a/b.go", "Read"),
        ("Ärger", "pkg/a.go", "Ärger"),
        ("refresh", "discovery/hetzner/hetzner.go", "discovery/hetzner\0refresh"),
        ("refresh", "main.go", "\0refresh"),
        ("refresh", "a\\b\\c.go", "a/b\0refresh"),
        ("_X", "p/f.go", "p\0_X"),
        ("ǅx", "p/f.go", "p\0ǅx"),
    ];
    for (name, file, want) in rows {
        let m = node("m", NodeKind::Method, name, name, file, Language::Go, 1);
        assert_eq!(go_method_key(&m), want, "{name} in {file}");
    }
}
