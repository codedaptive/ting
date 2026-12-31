// codechi:test zit
//! The method a word-named PHP receiver reaches on a class the file cannot name (fork `name-matcher.ts:9384-9395`).

use super::php_fixture::{decl, eloquent};
use super::php_unnamed_class_method::php_unnamed_class_method;

/// Each row: the class, the method name, whether it is the one class of its name, and the id of the method found.
#[test]
fn its_own_or_inherited_only_when_one_of_its_name() {
    let ctx = eloquent();
    let rows = [
        ("Eloquent::Pivot", "own", false, Some("Eloquent::Pivot::own")),
        ("Eloquent::Pivot", "save", true, Some("Eloquent::Model::save")),
        ("Eloquent::Pivot", "save", false, None),
        ("Eloquent::Base", "save", true, None),
    ];
    for (qn, name, only, expected) in rows {
        let found = php_unnamed_class_method(&decl(&ctx, qn), name, only, &ctx);
        assert_eq!(found.map(|m| m.id), expected.map(String::from), "{qn} {name} {only}");
    }
}
