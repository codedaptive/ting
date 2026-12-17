// codechi:test zut
//! `NodeCatalog::from_rows`: the lookups the fork's indexes answer.

use super::rank_fixture::{catalog, node};

#[test]
fn builds_the_name_id_and_ascii_lower_lookups_in_row_order() {
    let c = catalog(&[
        node("1", "Run", "a.rs"),
        node("2", "run", "b.rs"),
        node("3", "Run", "c.rs"),
        node("4", "ÉTÉ", "d.rs"),
    ]);
    assert_eq!(c.by_name["Run"], [0, 2]);
    assert_eq!(c.by_lower_name["run"], [0, 1, 2]);
    // SQLite's lower() folds ASCII only.
    assert_eq!(c.by_lower_name["ÉtÉ"], [3]);
    assert_eq!(c.by_id["3"], 2);
    assert_eq!(c.names, ["Run", "run", "ÉTÉ"]);
    assert_eq!(c.lowered_names, ["run", "run", "été"]);
    assert_eq!(c.revision, Some(1));
}

#[test]
fn joins_lowered_names_paths_and_qualified_runs_one_per_line() {
    let c = catalog(&[node("1", "getUser", "Src/A.rs"), node("2", "x", "Src/A.rs")]);
    assert_eq!(c.lowered_names_joined, "getuser\nx\n");
    assert_eq!(c.lowered_paths_joined, "src/a.rs\n");
    // Qualified names `Src/A.rs::getUser` and `Src/A.rs::x`, lowercased, split on everything but [a-z0-9].
    assert_eq!(c.qualified_runs_joined, "a\ngetuser\nrs\nsrc\nx\n");
}
