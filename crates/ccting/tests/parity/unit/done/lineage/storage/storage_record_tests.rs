// codechi:test zut
use crate::done::lineage::storage::storage_record;
use crate::done::lineage::storage::StorageKind::{Generation, Graph, Other, Search};
use crate::lineage_storage_fixtures::{file, step};

#[test]
fn zut_storage_record() {
    let mut first = step("01-first-checkout", vec![
        file("state", "graphs/z.db", Some(9), Graph),
        file("clone/.ccting", "ccting-own-2.db", Some(5), Generation),
        file("state", "graphs/z.search.db", Some(7), Search),
        file("clone/.ccting", "log", Some(3), Other),
    ], Some(31));
    first.pins = vec![
        ("z".into(), vec!["levels/1-zone".into(), "clone".into()]),
        ("a".into(), vec!["clone".into()]),
    ];
    let mut edit = step("02-edit", vec![
        file("clone/.ccting", "ccting-own-3.db", None, Generation),
        file("state", "graphs/y.db", None, Graph),
    ], None);
    edit.unread = vec!["clone".into(), "levels/1-zone".into()];
    for (record, expected) in [
        (first, "graph 9 B, generation 5 B, search 7 B, other 3 B, peak 31 B; \
            pins z: levels/1-zone, clone; a: clone"),
        (
            step("01-trunk", vec![], None),
            "graph 0 B, generation 0 B, search 0 B, other 0 B, peak unknown; pins none",
        ),
        (edit, "graph 0 B, generation 0 B, search 0 B, other 0 B, peak unknown; absent \
            clone/.ccting/ccting-own-3.db, state/graphs/y.db; status unknown for clone, levels/1-zone; \
            pins unknown"),
    ] {
        assert_eq!(storage_record(&record), expected, "{}", record.step);
    }
}
