// codechi:test zit
mod integration {
    use super::super::hidden_stamp::HiddenStamp;
    use super::super::hidden_totals::HiddenTotals;
    use super::super::hidden_totals_tests::sample;
    use super::super::read_hidden_totals::read_hidden_totals;
    use super::super::write_hidden_totals::write_hidden_totals;
    use crate::database::test_store::writer;

    #[test]
    fn hidden_totals_rows_round_trip_and_replace() {
        let (_dir, store) = writer("hidden-totals-rows");
        let rows = store.rows();
        assert_eq!(read_hidden_totals(&*rows).unwrap(), None);
        for (chain, content, totals, count) in [
            (vec![11], 19, sample(), 8),
            (vec![11, 28, 9], 19, sample(), 10),
            (vec![0], 27, HiddenTotals::default(), 2),
            (vec![u64::MAX], 0, sample(), 8),
        ] {
            let stamp = HiddenStamp { content, chain };
            write_hidden_totals(&*rows, &stamp, &totals).unwrap();
            assert_eq!(read_hidden_totals(&*rows).unwrap(), Some((stamp, totals)));
            assert_eq!(rows.count("hidden_totals", None).unwrap(), count);
        }
    }

    #[test]
    fn hidden_totals_rows_reject_incomplete_or_unknown_stamps() {
        let (_dir, store) = writer("incomplete-stamp");
        let rows = store.rows();
        let db = rusqlite::Connection::open(store.path()).unwrap();
        let stamp = HiddenStamp { content: 0, chain: vec![0, 2, 3] };
        for name in ["pin", "content", "below1", "unknown"] {
            write_hidden_totals(&*rows, &stamp, &HiddenTotals::default()).unwrap();
            if name == "unknown" {
                db.execute("INSERT INTO hidden_totals(class,name,count) VALUES ('stamp','unknown',1)", []).unwrap();
            } else {
                db.execute("DELETE FROM hidden_totals WHERE name = ?1", [name]).unwrap();
            }
            assert_eq!(read_hidden_totals(&*rows).unwrap(), None, "{name}");
        }
    }
}
