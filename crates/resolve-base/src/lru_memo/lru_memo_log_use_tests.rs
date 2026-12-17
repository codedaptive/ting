// codechi:test zit
//! `LruMemo::log_use`: one line per use, and past `2 * capacity + 16` lines a log rebuilt from the
//! live entries in stamp order.

use super::lru_memo::LruMemo;

fn log_x(memo: &mut LruMemo<u8>, uses: u64) {
    for stamp in 1..=uses {
        memo.log_use(stamp, "x".into());
    }
}

fn get_n(memo: &mut LruMemo<u8>, key: &str, times: usize) {
    for _ in 0..times {
        memo.get(key);
    }
}

/// Each row: the capacity, the uses made, and the log after them, worked out by hand.
#[test]
fn the_log_grows_one_line_per_use_and_is_rebuilt_past_its_bound() {
    let sixteen_x: Vec<(u64, &str)> = (1..=16).map(|stamp| (stamp, "x")).collect();
    type Uses = fn(&mut LruMemo<u8>);
    let rows: [(&str, usize, Uses, Vec<(u64, &str)>); 5] = [
        (
            "two uses, two lines",
            0,
            |memo| {
                memo.log_use(1, "x".into());
                memo.log_use(2, "y".into());
            },
            vec![(1, "x"), (2, "y")],
        ),
        // bound 16 for capacity 0: the sixteenth line is still kept as it came
        ("at the bound, nothing rebuilt", 0, |memo| log_x(memo, 16), sixteen_x),
        // the seventeenth line passes the bound; no entry is live, so nothing is left
        ("past the bound, no live entry", 0, |memo| log_x(memo, 17), vec![]),
        (
            // a at 1, b at 2, a at 3, b at 4..=20 (20 lines, the bound), a at 21: rebuilt
            "past the bound, live entries in stamp order",
            2,
            |memo| {
                memo.insert("a", 1);
                memo.insert("b", 2);
                get_n(memo, "a", 1);
                get_n(memo, "b", 17);
                get_n(memo, "a", 1);
            },
            vec![(20, "b"), (21, "a")],
        ),
        (
            // a at 1, b at 2, a removed, b at 3..=21: the 21st line rebuilds without a
            "past the bound, a removed entry's lines dropped",
            2,
            |memo| {
                memo.insert("a", 1);
                memo.insert("b", 2);
                memo.remove("a");
                get_n(memo, "b", 19);
            },
            vec![(21, "b")],
        ),
    ];
    for (row, capacity, uses, expected) in rows {
        let mut memo = LruMemo::new(capacity);
        uses(&mut memo);
        let log: Vec<(u64, String)> =
            memo.log.iter().map(|(stamp, key)| (*stamp, key.to_string())).collect();
        let expected: Vec<(u64, String)> =
            expected.into_iter().map(|(stamp, key)| (stamp, key.to_string())).collect();
        assert_eq!(log, expected, "{row}");
    }
}
