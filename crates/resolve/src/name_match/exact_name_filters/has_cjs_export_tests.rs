// codechi:test zut
//! `has_cjs_export`.

use super::has_cjs_export::has_cjs_export;

/// Fork name-matcher.ts:1951.
#[test]
fn cjs_exports() {
    let rows = [
        ("module.exports = f;", true),
        ("exports.f = f;", true),
        ("exports['f'] = f;", true),
        ("const reexports = 1;", false),
        ("export { f };", false),
    ];
    for (source, expected) in rows {
        assert_eq!(has_cjs_export(source), expected, "{source}");
    }
}
