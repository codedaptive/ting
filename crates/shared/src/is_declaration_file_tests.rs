// codechi:test zut
//! `is_declaration_file`: the fork's `/\.d\.[cm]?ts$/i`.

use super::is_declaration_file;

#[test]
fn zut_declaration_files_and_others() {
    let rows = [
        ("types/index.d.ts", true),
        ("a.d.mts", true),
        ("a.d.cts", true),
        ("A.D.TS", true),
        ("a.ts", false),
        ("a.d.tsx", false),
        ("a.d.ts.map", false),
        ("a.d.js", false),
        ("d.ts", false),
    ];
    for (path, expected) in rows {
        assert_eq!(is_declaration_file(path), expected, "{path}");
    }
}
