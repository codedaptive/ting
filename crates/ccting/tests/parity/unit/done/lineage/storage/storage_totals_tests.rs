// codechi:test zut
use crate::done::lineage::storage::storage_totals;
use crate::done::lineage::storage::StorageKind::{Generation, Graph, Other, Search};
use crate::lineage_storage_fixtures::{file, step};

#[test]
fn zut_storage_totals() {
    for (row, files, expected) in [
        ("empty", vec![], [0, 0, 0, 0]),
        (
            "logical bytes, excluding absent stores and peak",
            vec![
                file("state", "graphs/a.db", Some(7), Graph),
                file("clone/.ccting", "cache", Some(11), Other),
                file("state", "graphs/b.db", None, Graph),
                file("clone/.ccting", "ccting-own-1.db", Some(3), Generation),
                file("state", "graphs/a.search.db", Some(4), Search),
                file("state", "graphs/c.db", Some(6), Graph),
                file("clone/.ccting", "ccting-own-1.search.db", Some(5), Search),
            ],
            [13, 3, 9, 11],
        ),
    ] {
        assert_eq!(storage_totals(&step("04-edit", files, Some(90))), expected, "{row}");
    }
}
