// codechi:test rit
use super::plan_chunks::plan_chunks;
use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};
use std::ops::Range;

fn batch(paths: &[Option<&str>]) -> Vec<UnresolvedReference> {
    paths.iter().map(|path| UnresolvedReference {
        from_node_id: "source".into(),
        reference_name: "name".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 1,
        column: 1,
        file_path: path.map(str::to_owned),
        language: None,
        candidates: None,
        row_id: None,
        ..Default::default()
    }).collect()
}

#[test]
fn zut_empty_batch_has_no_chunks() {
    assert_eq!(plan_chunks(&[], 2), Vec::<std::ops::Range<usize>>::new());
}

#[test]
fn zut_one_file_fits_in_one_chunk() {
    assert_eq!(plan_chunks(&batch(&[Some("a"), Some("a"), Some("a")]), 10), vec![0..3]);
}

#[test]
fn zut_long_runs_split_only_between_sites() {
    let cases = [
        ("distinct sites", vec!["a"; 10], vec![], 3, vec![0..3, 3..6, 6..9, 9..10]),
        ("adjacent site", vec!["a"; 7], vec![(3, 2)], 3, vec![0..4, 4..7]),
        ("nonadjacent site", vec!["a"; 8], vec![(5, 1)], 3, vec![0..6, 6..8]),
        ("different names at a site", vec!["a"; 7], vec![(3, 2)], 3, vec![0..4, 4..7]),
        ("short run before long run", vec!["a", "a", "b", "b", "b", "b", "b"], vec![], 3, vec![0..3, 3..6, 6..7]),
    ];
    let mut failures = Vec::new();
    for (name, paths, same_sites, max, expected) in cases {
        let mut refs = batch(&paths.into_iter().map(Some).collect::<Vec<_>>());
        for (i, reference) in refs.iter_mut().enumerate() {
            reference.line = (i + 1).try_into().unwrap();
        }
        if name == "different names at a site" {
            refs[3].reference_name = "other".into();
        }
        for (index, original) in same_sites {
            refs[index].line = refs[original].line;
        }
        let actual = plan_chunks(&refs, max);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn zut_next_run_that_would_overflow_starts_a_chunk() {
    assert_eq!(plan_chunks(&batch(&[Some("a"), Some("a"), Some("b"), Some("c"), Some("c"), Some("c")]), 2), vec![0..2, 2..3, 3..6]);
}

#[test]
fn zut_small_files_are_packed_greedily() {
    assert_eq!(plan_chunks(&batch(&[Some("a"), Some("b"), Some("c"), Some("d"), Some("e")]), 2), vec![0..2, 2..4, 4..5]);
}

#[test]
fn zut_nonconsecutive_runs_of_one_file_are_independent() {
    assert_eq!(plan_chunks(&batch(&[Some("a"), Some("b"), Some("a")]), 2), vec![0..2, 2..3]);
}

#[test]
fn zut_consecutive_missing_paths_form_a_run() {
    assert_eq!(plan_chunks(&batch(&[None, None, Some("a")]), 1), vec![0..2, 2..3]);
}

#[test]
fn zut_zero_max_behaves_as_one() {
    assert_eq!(plan_chunks(&batch(&[Some("a"), Some("b")]), 0), vec![0..1, 1..2]);
}

#[test]
fn zut_generated_batches_split_only_between_sites_and_pack_greedily() {
    for len in 0..=6 {
        for mut encoded in 0..3_usize.pow(len) {
            let mut paths = Vec::new();
            for _ in 0..len {
                paths.push(match encoded % 3 { 0 => None, 1 => Some("a"), _ => Some("b") });
                encoded /= 3;
            }
            let pairs = (0..paths.len()).flat_map(|j| (0..j).map(move |i| Some((i, j))));
            for shared in std::iter::once(None).chain(pairs) {
                let mut refs = batch(&paths);
                for (line, reference) in (1..).zip(refs.iter_mut()) {
                    reference.line = line;
                }
                if let Some((i, j)) = shared {
                    refs[j].line = refs[i].line;
                }
                for max in 0..=5 {
                    assert_plan(&refs, max, &format!("paths={paths:?}, shared={shared:?}, max={max}"));
                }
            }
        }
    }
}

/// The contract's rules checked on one plan: the ranges cover the batch in order once; a cut inside a run falls only
/// where no site of that run is on both sides, and never inside a run of `max` or fewer; each chunk closes exactly
/// where the greedy closes it.
fn assert_plan(refs: &[UnresolvedReference], max: usize, case: &str) {
    let max = max.max(1);
    let runs = runs(refs);
    let run_of = |at: usize| runs.iter().find(|run| run.contains(&at)).cloned().unwrap();
    let cut_between_sites = |run: &Range<usize>, at: usize| {
        let site = |r: &UnresolvedReference| (r.from_node_id.clone(), r.line, r.column);
        refs[run.start..at].iter().all(|before| refs[at..run.end].iter().all(|after| site(before) != site(after)))
    };
    let is_piece_end = |at: usize| {
        let run = run_of(at - 1);
        at == run.end || (run.len() > max && cut_between_sites(&run, at))
    };
    let first_piece = |at: usize| (at + 1..=run_of(at).end).find(|&end| is_piece_end(end)).unwrap() - at;
    let is_run_start = |at: usize| runs.iter().any(|run| run.start == at);
    let mut end = 0;
    for range in plan_chunks(refs, max) {
        assert!(range.start == end && range.start < range.end, "{case}: {range:?} does not follow {end}");
        for at in range.start + 1..=range.end {
            if at < refs.len() && !is_piece_end(at) {
                assert!(at < range.end, "{case}: {range:?} cuts a run between references at one site, or a short run");
                continue;
            }
            let held = at - range.start;
            let first_overflows = at < refs.len() && is_run_start(at) && held + first_piece(at) > max;
            if at < range.end {
                assert!(held < max && !first_overflows, "{case}: {range:?} should have closed at {at}");
            } else if at < refs.len() {
                assert!(held >= max || first_overflows, "{case}: {range:?} closed before it was full");
            }
        }
        end = range.end;
    }
    assert_eq!(end, refs.len(), "{case}: the ranges stop short of the batch");
}

/// The batch's runs of consecutive references with one `file_path`.
fn runs(refs: &[UnresolvedReference]) -> Vec<Range<usize>> {
    let mut runs: Vec<Range<usize>> = Vec::new();
    for (at, reference) in refs.iter().enumerate() {
        match runs.last_mut() {
            Some(run) if refs[run.start].file_path == reference.file_path => run.end = at + 1,
            _ => runs.push(at..at + 1),
        }
    }
    runs
}
