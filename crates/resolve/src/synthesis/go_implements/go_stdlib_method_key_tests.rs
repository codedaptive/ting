// codechi:test zut
//! Fork 4fdda779 callback-synthesizer.ts:895-902 (`goStdlibMethodKey`).

use super::go_stdlib_method_key;

#[test]
fn zut_go_stdlib_method_key() {
    let rows = [
        (Some("io"), "Read", "Read"),
        (Some("testing"), "private", "std:testing\0private"),
        (Some("reflect"), "common", "std:reflect\0common"),
        (None, "x", "std:\0x"),
        (None, "Error", "Error"),
    ];
    for (import_path, name, want) in rows {
        assert_eq!(go_stdlib_method_key(import_path, name), want, "{import_path:?} {name}");
    }
}
