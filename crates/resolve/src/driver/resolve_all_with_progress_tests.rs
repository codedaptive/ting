// codechi:test rit
//! `resolve_all_with_progress`: intermediate counts and the unchanged resolution result.
//! They run a real `ReferenceResolver` (`frameworks_for`'s RefCell cache, `initialize`'s cache clear).

use std::ops::ControlFlow;

use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{EdgeKind, Language, NodeKind, UnresolvedReference};

fn reference(name: &str, kind: EdgeKind, line: u32) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "caller".into(),
        reference_name: name.into(),
        reference_kind: kind.into(),
        line,
        column: 0,
        file_path: None,
        language: None,
        candidates: None,
        row_id: None,
    }
}

fn graph() -> MemoryContext {
    context_of(vec![
        node(
            "caller", NodeKind::Function, "run", "a.ts::run", "a.ts",
            Language::Typescript, 1,
        ),
        node(
            "util", NodeKind::Function, "helper", "u.ts::helper", "u.ts",
            Language::Typescript, 1,
        ),
        node(
            "base", NodeKind::Class, "Base", "b.ts::Base", "b.ts",
            Language::Typescript, 1,
        ),
    ])
}

fn counts_for(len: usize) -> Vec<usize> {
    let ctx = graph();
    let refs = vec![reference("ghost", EdgeKind::Calls, 1); len];
    let mut counts = Vec::new();
    let ControlFlow::Continue(_) = ReferenceResolver::new(&ctx).resolve_all_with_progress(&refs, &mut |n| {
        counts.push(n);
        ControlFlow::Continue(())
    }) else { panic!("unexpected stop") };
    counts
}

#[test]
fn zut_a_break_from_progress_stops_the_batch() {
    for (label, len, threshold, expected_reports, expected_total) in [
        ("break at 100", 250, Some(100), vec![100], None),
        ("break at 200", 250, Some(200), vec![100, 200], None),
        ("continue", 250, None, vec![100, 200], Some(250)),
        ("no end report", 100, Some(1), vec![], Some(100)),
    ] {
        let ctx = context_of(vec![]);
        let refs = vec![reference("ghost", EdgeKind::Calls, 1); len];
        let mut reports = Vec::new();
        let result = ReferenceResolver::new(&ctx).resolve_all_with_progress(&refs, &mut |n| {
            reports.push(n);
            if threshold.is_some_and(|k| n >= k) { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
        });
        assert_eq!(reports, expected_reports, "{label}");
        match (result, expected_total) {
            (ControlFlow::Break(()), None) => {},
            (ControlFlow::Continue(result), Some(total)) => assert_eq!(result.stats.total, total, "{label}"),
            _ => panic!("unexpected outcome: {label}"),
        }
    }
}

mod integration {
    use super::*;

    #[test]
    fn zit_progress_for_250_references() {
        assert_eq!(counts_for(250), [100, 200]);
    }

    #[test]
    fn zit_progress_excludes_the_end_at_300_references() {
        assert_eq!(counts_for(300), [100, 200]);
    }

    #[test]
    fn zit_progress_is_empty_for_100_references() {
        assert!(counts_for(100).is_empty());
    }

    #[test]
    fn zit_progress_for_101_references() {
        assert_eq!(counts_for(101), [100]);
    }

    #[test]
    fn zit_progress_is_empty_for_no_references() {
        assert!(counts_for(0).is_empty());
    }

    #[test]
    fn zit_progress_continues_in_hundreds_for_larger_batches() {
        assert_eq!(counts_for(501), [100, 200, 300, 400, 500]);
    }

    #[test]
    fn zit_with_the_end_report_counts_strictly_rise_in_steps_of_at_most_100() {
        for len in 0..=350 {
            let mut counts = counts_for(len);
            counts.push(len);
            if len > 0 {
                assert!(counts.iter().all(|&n| n > 0), "len={len}: {counts:?}");
            }
            assert!(counts[0] <= 100, "len={len}: {counts:?}");
            for pair in counts.windows(2) {
                assert!(pair[0] < pair[1], "len={len}: {counts:?}");
                assert!(pair[1] - pair[0] <= 100, "len={len}: {counts:?}");
            }
        }
    }

    #[test]
    fn zit_progress_counts_restart_for_each_call() {
        let ctx = graph();
        let resolver = ReferenceResolver::new(&ctx);
        let refs = vec![reference("ghost", EdgeKind::Calls, 1); 101];
        let mut counts = Vec::new();
        let ControlFlow::Continue(_) = resolver.resolve_all_with_progress(&refs, &mut |n| {
            counts.push(n);
            ControlFlow::Continue(())
        }) else { panic!("unexpected stop") };
        let ControlFlow::Continue(_) = resolver.resolve_all_with_progress(&refs, &mut |n| {
            counts.push(n);
            ControlFlow::Continue(())
        }) else { panic!("unexpected stop") };
        assert_eq!(counts, [100, 100]);
    }

    #[test]
    fn zit_result_matches_resolve_all_with_prerequisites_and_missing_references() {
        let ctx = graph();
        let resolver = ReferenceResolver::new(&ctx);
        let mut refs = Vec::new();
        for group in 0..30 {
            refs.push(reference("helper", EdgeKind::Calls, group * 4 + 1));
            refs.push(reference("Base", EdgeKind::Extends, group * 4 + 2));
            refs.push(reference("ghost", EdgeKind::Calls, group * 4 + 3));
            refs.push(reference("Base", EdgeKind::Implements, group * 4 + 4));
        }
        let expected = resolver.resolve_all(&refs);
        let mut counts = Vec::new();
        let ControlFlow::Continue(actual) = resolver.resolve_all_with_progress(&refs, &mut |n| {
            counts.push(n);
            ControlFlow::Continue(())
        }) else { panic!("unexpected stop") };

        assert_eq!(counts, [100]);
        assert_eq!((actual.stats.total, actual.stats.resolved, actual.stats.unresolved), (120, 90, 30));
        assert_eq!(actual.stats.by_method.get("exact-match"), Some(&90));
        assert_eq!(actual.stats.by_method.len(), 1);
        assert_eq!(actual.resolved[0].original.line, 2);
        assert_eq!(actual.resolved[59].original.line, 120);
        assert_eq!(actual.resolved[60].original.line, 1);
        assert_eq!(actual.resolved, expected.resolved);
        assert_eq!(actual.unresolved, expected.unresolved);
        assert_eq!(actual.stats, expected.stats);
    }
}
