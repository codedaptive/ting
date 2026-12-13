//! `LruMemo::get`: a hit gives a copy and refreshes the entry, a miss gives nothing.

use resolve_base_cache::lru_memo::LruMemo;

/// Capacity 3 holding a, b and c (inserted in that order), then `hits` in order, then d and e
/// inserted: the keys still remembered and the keys gone, worked out by hand from
/// least-recently-used order.
#[test]
fn many_hits_keep_exact_least_recently_used_order() {
    let ten_rounds: Vec<&str> = ["b", "a", "c", "b", "a"].repeat(10);
    let thirty_c_then_a_b: Vec<&str> = ["c"; 30].into_iter().chain(["a", "b"]).collect();
    let rows: [(&str, &[&str], [&str; 3], [&str; 2]); 3] = [
        // after the hits, oldest first: c, b, a; d evicts c, e evicts b
        ("five hits", &["b", "a", "c", "b", "a"], ["a", "d", "e"], ["b", "c"]),
        // 53 uses appended, past the compaction bound of 22 for capacity 3: same order as five hits
        ("fifty hits, compacted", &ten_rounds, ["a", "d", "e"], ["b", "c"]),
        // 35 uses appended, compacted mid-run; after the hits, oldest first: c, a, b;
        // d evicts c, e evicts a
        ("thirty-two hits, compacted", &thirty_c_then_a_b, ["b", "d", "e"], ["a", "c"]),
    ];
    for (row, hits, kept, gone) in rows {
        let mut memo = LruMemo::new(3);
        memo.insert("a", "a");
        memo.insert("b", "b");
        memo.insert("c", "c");
        for hit in hits {
            assert_eq!(memo.get(hit), Some(*hit), "{row}: hit {hit}");
        }
        memo.insert("d", "d");
        memo.insert("e", "e");
        for key in gone {
            assert_eq!(memo.get(key), None, "{row}: {key} evicted");
        }
        for key in kept {
            assert_eq!(memo.get(key), Some(key), "{row}: {key} kept");
        }
    }
}
