use super::*;

#[test]
fn deletion_belongs_to_symbol_spanning_both_sides() {
    assert_eq!(
        seeds(
            &store(),
            with_hunk(range(4, 4, true), vec![line(None, '-', "code")], None, 0)
        ),
        ["inner"]
    );
}
#[test]
fn ownerless_nonblank_deletion_seeds_file() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == shared_model::NodeKind::File || n.id == "inner");
    assert_eq!(
        seeds(&s, with_hunk(range(5, 5, true), vec![line(None, '-', "code")], None, 0)),
        ["file:src/a.rs"]
    );
}
#[test]
fn ownerless_all_blank_deletion_seeds_nothing() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == shared_model::NodeKind::File || n.id == "inner");
    assert!(seeds(&s, with_hunk(range(5, 5, true), vec![line(None, '-', " ")], None, 0)).is_empty());
}
#[test]
fn counted_blank_deletion_includes_dropped_lines() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == shared_model::NodeKind::File || n.id == "inner");
    let shape = HunkShape {
        removed: 2,
        blank_added: vec![],
        removed_all_blank: true,
    };
    assert!(seeds(&s, with_hunk(range(5, 5, true), vec![], Some(shape), 2)).is_empty());
}
#[test]
fn hand_built_blank_deletion_with_dropped_lines_seeds_file() {
    let mut s = store();
    s.nodes.retain(|n| n.kind == shared_model::NodeKind::File || n.id == "inner");
    assert_eq!(
        seeds(&s, with_hunk(range(5, 5, true), vec![line(None, '-', " ")], None, 1)),
        ["file:src/a.rs"]
    );
}
#[test]
fn no_ranges_seeds_the_whole_file() {
    assert_eq!(seeds(&store(), changed("src/a.rs")), ["file:src/a.rs"]);
}
#[test]
fn deleted_and_unindexed_files_are_reported_not_seeded() {
    let mut deleted = changed("gone.rs");
    deleted.status = ChangeStatus::Deleted;
    let r = blast_radius(&store_over(&store()), vec![deleted, changed("unknown.rs")], "HEAD", None, false).unwrap();
    assert_eq!(r.deleted, ["gone.rs"]);
    assert_eq!(r.unindexed, ["unknown.rs"]);
    assert!(r.seeds.is_empty());
}
