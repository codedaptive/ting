// codechi:test zut
use std::ops::ControlFlow;

use super::ReferenceResolver;
use ::resolve_base::test_support::context_of;
use ::shared::{EdgeKind, UnresolvedReference};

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
