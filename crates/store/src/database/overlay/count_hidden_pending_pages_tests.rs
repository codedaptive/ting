// codechi:test zut
use super::count_hidden_pending_pages::count_hidden_pending_pages;
use crate::database::test_store::reference;

#[test]
fn counts_distinct_hidden_ids_across_pending_pages() {
    for (page, end, hidden, repeat, expected) in [
        (2, 7, vec![2, 3, 6], false, 3),
        (1000, 7, vec![2, 3, 6], false, 3),
        (2, 7, vec![], false, 0),
        (2, 0, vec![2, 3, 6], false, 0),
        (3, 7, vec![3], true, 1),
    ] {
        let rows: Vec<_> = (1..=end)
            .map(|id| {
                let mut row = reference("a", "b", "a.ts");
                row.row_id = Some(id);
                row
            })
            .collect();
        let count = count_hidden_pending_pages(
            page,
            |after, limit| {
                let cursor = if repeat && after == 3 { 2 } else { after };
                Ok(rows.iter().filter(|row| row.row_id > Some(cursor)).take(limit).cloned().collect())
            },
            |row| row.row_id.is_some_and(|id| hidden.contains(&id)),
        )
        .unwrap();
        assert_eq!(count, expected, "page={page} end={end} hidden={hidden:?} repeat={repeat}");
    }
}
