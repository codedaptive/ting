// codechi:test zut
//! `has_esm_export`.

use super::has_esm_export::has_esm_export;

/// Fork name-matcher.ts:1950.
#[test]
fn esm_exports() {
    let rows = [
        ("export const a = 1;", true),
        ("x;\nexport { a };", true),
        ("export * from 'b';", true),
        ("declare global {}", true),
        ("exported();", false),
        ("const x = 1;", false),
    ];
    for (code, expected) in rows {
        assert_eq!(has_esm_export(code), expected, "{code}");
    }
}
