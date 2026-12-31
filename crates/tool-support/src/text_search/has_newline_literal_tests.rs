// codechi:test zut
use super::has_newline_literal::has_newline_literal;

#[test]
fn zut_has_newline_literal_answers_as_ripgrep_refuses() {
    // (pattern, ripgrep 15.2.0 refuses it as a literal line feed), each probed with rg -e.
    let rows = [
        (r"\n", true),
        (r"[\n]", true),
        ("a\nb", true),
        ("[\n]", true),
        (r"\x0A", true),
        (r"\x0a", true),
        (r"\x{a}", true),
        (r"[\x{A}]", true),
        (r"\u{000A}", true),
        (r"\u000A", true),
        (r"\U0000000A", true),
        (r"[\n\n]", true),
        (r"[\x0A]", true),
        (r"[\n-\n]", true),
        (r"[[\n]]", true),
        (r"(?i)\n", true),
        (r"\n*", true),
        (r"\pL\n", true),
        (r"(?-u:\x0A)", true),
        (r"(?x:a\n)", true),
        ("(?x:a)\n", true),
        ("(?x)(?-x)\n", true),
        ("needle", false),
        (r"\s", false),
        (r"[a\n]", false),
        (r"[^\n]", false),
        (r"[\x09-\x0A]", false),
        (r"(?s).", false),
        (r"\\n", false),
        (r"\b{start}", false),
        (r"\z", false),
        ("(?x)a\nb", false),
        ("(?x)a#c\nb", false),
    ];
    let failures: Vec<_> = rows
        .iter()
        .filter(|(pattern, refused)| has_newline_literal(pattern) != *refused)
        .map(|(pattern, refused)| format!("{pattern:?}: expected {refused}"))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
