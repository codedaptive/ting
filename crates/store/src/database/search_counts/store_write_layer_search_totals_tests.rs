// codechi:test zit
mod integration {
    use crate::database::test_store::writer;
    use crate::{LayerSearchTotals, SearchTotals};

    #[test]
    fn round_trips_and_replaces_both_sides() {
        let (_dir, store) = writer("write-layer-search-totals");
        for totals in [
            LayerSearchTotals {
                own: SearchTotals { documents: 4_294_967_297, tokens: 9_223_372_036_854_775_807 },
                hidden: SearchTotals { documents: 42, tokens: 5_000_000_000 },
            },
            LayerSearchTotals {
                own: SearchTotals { documents: 0, tokens: 0 },
                hidden: SearchTotals { documents: 7, tokens: 19 },
            },
        ] {
            store.write_layer_search_totals(&totals).unwrap();
            assert_eq!(store.layer_search_totals().unwrap(), Some(totals));
        }
    }
}
