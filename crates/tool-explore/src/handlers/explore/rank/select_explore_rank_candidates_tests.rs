// codechi:test rit
use super::select_explore_rank_candidates::select_explore_rank_candidates;
use super::ExploreFileGroup;
use ::shared::Language;
use ::shared::NodeKind;
use crate::explore::diagnostics::ExploreCandidateMeta;
use ::tool_support::project::test_project::node;

fn scored(path: &str, score: f64) -> ExploreFileGroup {
    ExploreFileGroup {
        path: path.into(),
        nodes: Vec::new(),
        meta: ExploreCandidateMeta {
            score,
            ..Default::default()
        },
    }
}

fn low(path: &str, score: f64) -> ExploreFileGroup {
    let mut f = scored(path, score);
    f.meta.low_value = true;
    f
}

fn pinned(path: &str, score: f64) -> ExploreFileGroup {
    let mut f = scored(path, score);
    f.meta.pinned = true;
    f
}

fn with_nodes(path: &str, score: f64, count: usize) -> ExploreFileGroup {
    let mut f = scored(path, score);
    f.nodes = (0..count)
        .map(|i| {
            node(
                &format!("{path}:{i}"),
                NodeKind::Function,
                path,
                Language::Typescript,
            )
        })
        .collect();
    f
}

fn paths(files: &[ExploreFileGroup]) -> Vec<&str> {
    files.iter().map(|f| f.path.as_str()).collect()
}

#[test]
fn a_test_word_in_the_query_keeps_low_value_files_a_longer_word_does_not() {
    let all = [
        scored("src/a.ts", 10.0),
        low("src/l.test.ts", 9.0),
        scored("src/b.ts", 8.0),
    ];
    let (relevant, past_low_value, _, _) =
        select_explore_rank_candidates(&all, "verify the parser");
    assert_eq!(past_low_value, 3);
    assert_eq!(paths(&relevant), ["src/a.ts", "src/l.test.ts", "src/b.ts"]);

    let (relevant, past_low_value, _, _) =
        select_explore_rank_candidates(&all, "attestation parser");
    assert_eq!(past_low_value, 2);
    assert_eq!(paths(&relevant), ["src/a.ts", "src/b.ts"]);
}

#[test]
fn low_value_files_are_dropped_only_while_two_files_are_not_low_value() {
    let one_plain = [scored("src/a.ts", 5.0), low("src/l.ts", 9.0)];
    let (relevant, past_low_value, _, _) = select_explore_rank_candidates(&one_plain, "parser");
    assert_eq!(past_low_value, 2);
    assert_eq!(paths(&relevant), ["src/l.ts", "src/a.ts"]);

    let two_plain = [
        scored("src/a.ts", 5.0),
        scored("src/b.ts", 4.0),
        low("src/l.ts", 9.0),
    ];
    let (relevant, past_low_value, _, _) = select_explore_rank_candidates(&two_plain, "parser");
    assert_eq!(past_low_value, 2);
    assert_eq!(paths(&relevant), ["src/a.ts", "src/b.ts"]);
}

#[test]
fn a_pinned_file_passes_the_floor_and_three_survivors_skip_the_fallback() {
    let all = [
        scored("src/a.ts", 100.0),
        pinned("src/p.ts", 0.5),
        scored("src/b.ts", 50.0),
        scored("src/e.ts", 9.0),
    ];
    let (relevant, past_low_value, floor, past_floor) =
        select_explore_rank_candidates(&all, "parser");
    assert_eq!(floor, 10.0);
    assert_eq!(past_low_value, 4);
    assert_eq!(paths(&relevant), ["src/a.ts", "src/p.ts", "src/b.ts"]);
    assert_eq!(past_floor, 3);
}

#[test]
fn the_floor_is_a_fifth_of_the_top_score_held_between_one_and_ten() {
    for (top, expected) in [(100.0, 10.0), (25.0, 5.0), (2.0, 1.0)] {
        let all = [scored("src/a.ts", top)];
        let (_, _, floor, _) = select_explore_rank_candidates(&all, "parser");
        assert_eq!(floor, expected, "floor for top score {top}");
    }
}

#[test]
fn when_no_file_reaches_the_floor_any_positive_score_is_kept() {
    let all = [
        scored("src/a.ts", 0.5),
        scored("src/b.ts", 0.2),
        scored("src/z.ts", 0.0),
    ];
    let (relevant, _, floor, past_floor) = select_explore_rank_candidates(&all, "parser");
    assert_eq!(floor, 1.0);
    assert_eq!(paths(&relevant), ["src/a.ts", "src/b.ts"]);
    assert_eq!(past_floor, 2);
}

#[test]
fn a_short_fallback_keeps_scores_of_one_or_more() {
    let all = [
        scored("src/top.ts", 50.0),
        scored("src/one.ts", 1.0),
        scored("src/low.ts", 0.99),
    ];
    let (relevant, _, floor, past_floor) = select_explore_rank_candidates(&all, "parser");
    assert_eq!(floor, 10.0);
    assert_eq!(paths(&relevant), ["src/top.ts", "src/one.ts"]);
    assert_eq!(past_floor, 2);
}

#[test]
fn the_fallback_orders_pinned_then_score_then_node_count_and_keeps_three() {
    let all = [
        with_nodes("src/x.ts", 2.0, 1),
        with_nodes("src/y.ts", 2.0, 3),
        with_nodes("src/z.ts", 2.0, 3),
        pinned("src/p.ts", 0.5),
        scored("src/top.ts", 50.0),
    ];
    let (relevant, _, _, past_floor) = select_explore_rank_candidates(&all, "parser");
    assert_eq!(paths(&relevant), ["src/p.ts", "src/top.ts", "src/y.ts"]);
    assert_eq!(past_floor, 3);
}
