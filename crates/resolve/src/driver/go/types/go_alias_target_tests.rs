// codechi:test rit
use super::go_types_fixture::go_project;
use super::{go_alias_target, GoTypeRef};
use crate::driver::go::GoMemo;
use ::resolve_base::context::ResolutionContext;

#[test]
fn reads_the_project_type_an_alias_names() {
    // Fork name-matcher.ts:25945-25981.
    let (ctx, go) = (go_project(), GoMemo::default());
    let project = |name: &str, dir: &str| Some(Some(GoTypeRef { name: name.into(), dir: dir.into() }));
    let rows = [
        ("pointer to a bare type", "ptr", project("Base", "store")),
        ("generic alias with a comment", "items", project("List", "store")),
        ("qualified project type", "other_m", project("Manager", "store")),
        ("type from outside the project", "ctx", Some(None)),
        ("func type", "fn", Some(None)),
        ("predeclared type", "num", Some(None)),
        ("defined type", "dur", None),
        ("struct", "manager", None),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(label, id, want)| {
            let node = ctx.get_node_by_id(id).expect(id);
            let got = go_alias_target(&node, &ctx, &go);
            (got != *want).then(|| format!("{label}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
