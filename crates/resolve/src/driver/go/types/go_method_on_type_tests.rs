// codechi:test rit
use super::go_method_on_type;
use super::go_types_fixture::go_project;
use crate::driver::go::GoMemo;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language};

#[test]
fn the_package_that_declares_the_type_decides_its_method() {
    // Fork name-matcher.ts:16357-16360, 25884-25943.
    let (ctx, go) = (go_project(), GoMemo::default());
    let r = uref("main", "m", EdgeKind::Calls.into(),"main.go", Language::Go, 12);
    let rows = [
        ("own package over a namesake", "Manager", "Flush", Some("store"), Some("store_flush")),
        ("a namesake in another package is not taken", "Manager", "Close", Some("store"), None),
        ("without a package, by name", "Manager", "Close", None, Some("other_close")),
        ("promoted through an embedded type", "Manager", "Reset", Some("store"), Some("base_reset")),
        ("promoted through two embeddings", "Manager", "Save", Some("store"), Some("item_save")),
        ("through an alias", "Ptr", "Reset", Some("store"), Some("base_reset")),
        ("declared in an unread file", "Manager", "String", Some("store"), None),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(label, ty, method, dir, want)| {
            let got = go_method_on_type(ty, method, &r, &ctx, &go, *dir, 0.9, ResolvedBy::InstanceMethod, 0)
                .map(|found| found.target_node_id);
            (got.as_deref() != *want).then(|| format!("{label}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
