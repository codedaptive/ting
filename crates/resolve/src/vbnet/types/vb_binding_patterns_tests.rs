// codechi:test zit
use std::sync::Arc;

use regex::Regex;

use super::vb_binding_patterns::vb_binding_patterns;
use super::vb_patterns::VbPatterns;

// Fork vbnet-receivers.ts:214-258 (`patternsFor`), for the name `x`: each row is the pattern, the line, the capture
// group read (0 the whole match) and what it holds; `None` where the pattern does not match or the group is unset.
// Patterns are case-insensitive and cached per lowercased name.
#[test]
fn zut_vb_binding_patterns() {
    type Pick = fn(&VbPatterns) -> &Regex;
    let rows: [(&str, Pick, &str, usize, Option<&str>); 13] = [
        ("name", |p| &p.name, "a = X + 1", 0, Some("X")),
        (
            "as_clause",
            |p| &p.as_clause,
            "x As Integer",
            0,
            Some("x As "),
        ),
        ("as_clause", |p| &p.as_clause, "x As Integer", 2, None),
        (
            "as_clause",
            |p| &p.as_clause,
            "x() As New Foo",
            1,
            Some("()"),
        ),
        (
            "as_clause",
            |p| &p.as_clause,
            "x() As New Foo",
            2,
            Some("New "),
        ),
        (
            "as_clause",
            |p| &p.as_clause,
            "X AS integer",
            0,
            Some("X AS "),
        ),
        ("as_clause", |p| &p.as_clause, "y As Integer", 0, None),
        (
            "listed",
            |p| &p.listed,
            "Dim x, y As Integer",
            0,
            Some("Dim x, y As "),
        ),
        ("type_char", |p| &p.type_char, "Dim x$", 1, Some("$")),
        ("inferred", |p| &p.inferred, "Dim x = 1", 0, Some("Dim x =")),
        ("inferred", |p| &p.inferred, "Dim xy = 1", 0, None),
        (
            "for_each",
            |p| &p.for_each,
            "For Each x In items",
            1,
            Some("items"),
        ),
        ("loose", |p| &p.loose, "Catch x", 0, Some("Catch x")),
    ];
    let p = vb_binding_patterns("x").expect("patterns for x");
    for (label, pick, line, group, want) in rows {
        let got = pick(&p)
            .captures(line)
            .and_then(|c| c.get(group))
            .map(|m| m.as_str());
        assert_eq!(got, want, "{label} on {line:?} group {group}");
    }
    let upper = vb_binding_patterns("X").expect("patterns for X");
    let lower = vb_binding_patterns("x").expect("patterns for x again");
    assert!(Arc::ptr_eq(&upper, &lower), "X and x share one cached Arc");
}
