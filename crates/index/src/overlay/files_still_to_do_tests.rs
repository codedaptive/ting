// codechi:test zut
use std::collections::HashMap;

use super::files_still_to_do::files_still_to_do;

#[test]
fn files_still_to_do_preserves_candidate_order() {
    let candidates = ["z", "a", "b"].map(String::from);
    let disk = HashMap::from([("z", "one"), ("a", "two")]);
    let hash = |path: &str| disk.get(path).map(|s| s.to_string());
    for (case, rows, finished, expected) in [
        ("nothing written", vec![], false, vec!["z", "a", "b"]),
        ("matching", vec![("a", "two")], false, vec!["z", "b"]),
        ("changed", vec![("z", "old")], false, vec!["z", "a", "b"]),
        ("finished", vec![], true, vec![]),
        ("unreadable", vec![("b", "three")], false, vec!["z", "a", "b"]),
    ] {
        let written = rows.into_iter().map(|(p, h)| (p.to_owned(), h.to_owned())).collect();
        assert_eq!(files_still_to_do(&candidates, &written, &hash, finished), expected, "{case}");
    }
}

#[test]
fn a_cut_layer_build_keeps_committed_batches_and_the_next_run_continues_with_small_batches() {
    use crate::engine::layer_batch_size;
    use std::time::Duration;

    let candidates: Vec<_> = (0..300).map(|i| format!("f{i:03}")).collect();
    let hash = |_: &str| Some(String::from("h"));
    let mut written = HashMap::new();
    let deadline = Duration::from_secs(1200);
    let per_file = Duration::from_secs(10);
    assert!(per_file * 200 > deadline);
    for _ in 0..5 {
        let todo = files_still_to_do(&candidates, &written, &hash, false);
        assert_eq!(todo, candidates[written.len()..]);
        if todo.is_empty() {
            break;
        }
        let mut remaining = todo.as_slice();
        let mut left = deadline;
        let mut last = None;
        while !remaining.is_empty() && !left.is_zero() {
            let size = layer_batch_size(last, left, 200);
            assert!(size > 0);
            if last.is_none() {
                assert_eq!(size, 1);
            }
            let (batch, rest) = remaining.split_at(size.min(remaining.len()));
            let cost = per_file * u32::try_from(batch.len()).unwrap();
            assert!(cost <= left, "batch would be cut: {cost:?} exceeds {left:?}");
            written.extend(batch.iter().map(|path| (path.clone(), String::from("h"))));
            left -= cost;
            last = Some((batch.len(), cost));
            remaining = rest;
        }
        assert!(written.len() > candidates.len() - todo.len());
    }
    assert_eq!(written.len(), 300);
}
