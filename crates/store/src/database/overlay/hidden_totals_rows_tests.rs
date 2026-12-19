mod integration {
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
        for (pin, content, totals, count) in [
            (11, 19, sample(), 8),
            (0, 27, HiddenTotals::default(), 2),
            (u64::MAX, 0, sample(), 8),
        ] {
            write_hidden_totals(&*rows, pin, content, &totals).unwrap();
            assert_eq!(read_hidden_totals(&*rows).unwrap(), Some((pin, content, totals)));
            assert_eq!(rows.count("hidden_totals", None).unwrap(), count);
        }
    }
}
