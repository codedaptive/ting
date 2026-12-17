// codechi:test zut
//! The type of the variable a PHP property is assigned from. Expected values from fork
//! `inferPhpAssignedPropertyType`, name-matcher.ts:24290-24349.

use super::php_assigned_property_type::php_assigned_property_type;

#[test]
fn zut_php_assigned_property_type() {
    let rows: [(&str, &[&str], usize, Option<&str>); 5] = [
        (
            "typed parameter on the function line above",
            &["function __construct(Repo $repo) {", "    $this->prop = $repo;", "}", "function run() { $this->prop->go(); }"],
            3,
            Some("Repo"),
        ),
        ("no assignment", &["function run() { $this->prop->go(); }"], 0, None),
        (
            "assignment below the call, from a constructed local",
            &["function run() { $this->prop->go(); }", "function set() {", "    $made = new Made();", "    $this->prop = $made;", "}"],
            0,
            Some("Made"),
        ),
        (
            "another method's variable never types it",
            &["function other(Wrong $repo) {}", "function set($repo) {", "    $this->prop = $repo;", "}"],
            2,
            None,
        ),
        (
            "nearest assignment at or above the call wins",
            &["function a(First $x) { $this->prop = $x; }", "function b(Second $y) { $this->prop = $y; }", "$this->prop->go();"],
            2,
            Some("Second"),
        ),
    ];
    for (label, lines, call, expected) in rows {
        let lines: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
        assert_eq!(php_assigned_property_type("prop", &lines, call).as_deref(), expected, "{label}");
    }
}
