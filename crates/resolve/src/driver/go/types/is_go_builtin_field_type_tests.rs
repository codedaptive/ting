// codechi:test zut
use super::is_go_builtin_field_type;

#[test]
fn names_only_predeclared_types_and_type_keywords() {
    // Fork name-matcher.ts:29187-29194.
    let rows = [
        ("string", true),
        ("error", true),
        ("any", true),
        ("uintptr", true),
        ("complex128", true),
        ("chan", true),
        ("interface", true),
        ("Mutex", false),
        ("String", false),
        ("int128", false),
        ("", false),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter(|(name, want)| is_go_builtin_field_type(name) != *want)
        .map(|(name, want)| format!("{name:?}: want {want}"))
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
