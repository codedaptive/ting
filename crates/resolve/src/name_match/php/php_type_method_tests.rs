// codechi:test zit
//! The method of a PHP type named by its qualified name (fork `name-matcher.ts:9412-9429`).

use super::php_fixture::eloquent;
use super::php_type_method::php_type_method;

/// Each row: the type's qualified name, the method name, and the answer: no such type, no such method, or its id.
#[test]
fn own_or_reached_method_or_no_type() {
    let ctx = eloquent();
    let rows = [
        ("Eloquent::Pivot", "getForeignKey", Some(Some("Eloquent::AsPivot::getForeignKey"))),
        ("Eloquent::Pivot", "own", Some(Some("Eloquent::Pivot::own"))),
        ("Eloquent::Model", "getForeignKey", Some(Some("Eloquent::Model::getForeignKey"))),
        ("Eloquent::Base", "save", Some(None)),
        ("Eloquent::Nope", "save", None),
        ("Eloquent::Pivot::own", "own", None),
    ];
    for (qn, name, expected) in rows {
        let found = php_type_method(qn, name, &ctx).map(|m| m.map(|m| m.id));
        assert_eq!(found, expected.map(|m| m.map(String::from)), "{qn} {name}");
    }
}
