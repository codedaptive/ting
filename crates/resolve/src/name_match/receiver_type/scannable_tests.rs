// codechi:test zut
//! Which lines the PHP property scans read (fork `!line || line.length > 10_000`, name-matcher.ts:24290-24349).

use super::scannable::scannable;

#[test]
fn zut_scannable() {
    let at_limit = "x".repeat(10_000);
    let over_limit = "x".repeat(10_001);
    let rows: [(&str, &str, bool); 4] = [
        ("empty line", "", false),
        ("short line", "$this->prop = $repo;", true),
        ("10,000 UTF-16 units", &at_limit, true),
        ("10,001 UTF-16 units", &over_limit, false),
    ];
    for (label, line, expected) in rows {
        assert_eq!(scannable(line), expected, "{label}");
    }
}
