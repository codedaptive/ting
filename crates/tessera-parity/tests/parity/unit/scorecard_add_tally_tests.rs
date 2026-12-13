use crate::scorecard::{add_tally, EntryTally};

fn zut_add_tally() {
    for (case, mut total, part, want) in [
        ("all fields", EntryTally { expected: 2, found: 3, returned: 4, right: 5, line_differs: 6 },
            EntryTally { expected: 7, found: 8, returned: 9, right: 10, line_differs: 11 },
            EntryTally { expected: 9, found: 11, returned: 13, right: 15, line_differs: 17 }),
    ] {
        add_tally(&mut total, part);
        assert_eq!(total, want, "{case}");
    }
}

case_table! {
    zut_add_tally,
}
