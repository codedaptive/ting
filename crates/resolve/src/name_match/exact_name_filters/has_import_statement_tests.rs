// codechi:test zut
//! `has_import_statement`.

use super::has_import_statement::has_import_statement;

/// Fork name-matcher.ts:1936.
#[test]
fn import_statements() {
    let rows = [
        ("x;\nimport a from 'b';", true),
        ("  import { a } from 'b';", true),
        ("import * as a from 'b';", true),
        ("import 'side-effect';", true),
        ("const m = import('b');", false),
        ("important();", false),
    ];
    for (code, expected) in rows {
        assert_eq!(has_import_statement(code), expected, "{code}");
    }
}
