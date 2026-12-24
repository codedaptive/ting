// codechi:test zit
use crate::database::test_store::writer;
use crate::{LayerSearchTotals, SearchTotals};

#[test]
fn reads_unrecorded_and_recorded_sides() {
    let (_dir, store) = writer("read-layer-search-totals");
    assert_eq!(store.layer_search_totals().unwrap(), None);
    let db = rusqlite::Connection::open(store.path()).unwrap();
    db.execute(
        "INSERT INTO layer_search_totals (side, documents, tokens) VALUES
         ('hidden', 3, 27), ('own', 12, 99)",
        [],
    ).unwrap();
    assert_eq!(store.layer_search_totals().unwrap(), Some(LayerSearchTotals {
        own: SearchTotals { documents: 12, tokens: 99 },
        hidden: SearchTotals { documents: 3, tokens: 27 },
    }));
}
