// codechi:test rit
use std::collections::HashSet;

use persistence_kit::Storage;

use super::load_tier_sets::load_tier_sets;
use ::shared::test_support::TempDir;
use crate::search::corpus::doc_row::doc_row;
use crate::search::corpus::doc_tier::DocTier;
use crate::search::corpus::search_schema::search_schema;
use crate::search::corpus::sidecar_storage::sidecar_storage;

#[test]
fn delta_rows_are_live_and_retired_and_base_rows_are_neither() {
    let dir = TempDir::new("tier-sets");
    let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    let rows = storage.row_store();
    for (id, tier) in [
        ("b", DocTier::Base),
        ("d", DocTier::Delta),
        ("r", DocTier::Retired),
    ] {
        rows.insert("search_docs", doc_row(id, "f", 1, tier))
            .unwrap();
    }
    let (delta_live, retired) = load_tier_sets(rows.as_ref()).unwrap();
    assert_eq!(delta_live, HashSet::from(["d".to_string()]));
    assert_eq!(retired, HashSet::from(["d".to_string(), "r".to_string()]));
}
