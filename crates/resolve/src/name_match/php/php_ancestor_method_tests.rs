// codechi:test zit
//! The method a PHP type reaches past its own (fork `name-matcher.ts:9349-9368`).

use super::php_ancestor_method::php_ancestor_method;
use super::php_fixture::{decl, eloquent};

/// Each row: the type, the method name and the id of the method reached.
#[test]
fn traits_first_then_up_what_it_extends() {
    let ctx = eloquent();
    let rows = [
        // Pivot takes getForeignKey from its trait AsPivot, not from Model above it.
        ("Eloquent::Pivot", "getForeignKey", Some("Eloquent::AsPivot::getForeignKey")),
        ("Eloquent::Pivot", "save", Some("Eloquent::Model::save")),
        ("Eloquent::Pivot", "boot", Some("Eloquent::Base::boot")),
        ("Eloquent::Pivot", "own", None),
        ("Eloquent::Pivot", "missing", None),
        ("A", "x", None),
    ];
    for (qn, name, expected) in rows {
        let found = php_ancestor_method(&decl(&ctx, qn), name, &ctx);
        assert_eq!(found.map(|m| m.id), expected.map(String::from), "{qn} {name}");
    }
}
