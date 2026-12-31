// codechi:test rit
//! Where the function around a reference starts.

use super::enclosing_scope_start_line::enclosing_scope_start_line;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

const FILE: &str = "struct Holder {\n    func outer() {\n        func inner() {\n            run()\n        }\n    }\n}\nlet top = 1\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_innermost_function_holding_the_line_or_line_one() {
    let ctx = swift_project(&[("Sources/A/H.swift", FILE)]);
    let at = |line| {
        uref(
            "c",
            "run",
            EdgeKind::Calls.into(),
            "Sources/A/H.swift",
            Language::Swift,
            line,
        )
    };
    assert_eq!(enclosing_scope_start_line(&at(4), &ctx), 3);
    assert_eq!(enclosing_scope_start_line(&at(6), &ctx), 2);
    assert_eq!(enclosing_scope_start_line(&at(8), &ctx), 1);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn another_languages_function_is_not_the_scope() {
    let ctx = swift_project(&[("Sources/A/H.swift", FILE)]);
    let r = uref(
        "c",
        "run",
        EdgeKind::Calls.into(),
        "Sources/A/H.swift",
        Language::Kotlin,
        4,
    );
    assert_eq!(enclosing_scope_start_line(&r, &ctx), 1);
}
