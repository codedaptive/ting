use super::{
    cold_run_tests::{context, reference},
    resolve_cold_in_memory,
};
use ::shared::EdgeKind;
#[test]
fn phases_resolve_in_order_and_park_only_failures() {
    let refs = [
        reference(2, "helper", EdgeKind::Calls),
        reference(3, "missing", EdgeKind::Calls),
        reference(4, "Base", EdgeKind::Extends),
    ];
    for (workers, batch) in [(0, 0), (1, 2), (4, 1)] {
        let mut reports = Vec::new();
        let out = resolve_cold_in_memory(&context(&refs), &refs, workers, batch, &mut |n| {
            reports.push(n)
        })
        .unwrap();
        let edges: Vec<_> = out
            .resolved_edges
            .iter()
            .map(|e| (e.source.as_str(), e.target.as_str(), e.kind))
            .collect();
        assert_eq!(
            edges,
            [
                ("child", "base", EdgeKind::Extends),
                ("child", "helper", EdgeKind::Calls)
            ],
            "workers={workers}"
        );
        assert_eq!(
            out.failed_refs
                .iter()
                .map(|r| (r.row_id, r.reference_name.as_str()))
                .collect::<Vec<_>>(),
            [(Some(3), "missing")]
        );
        assert_eq!(
            (
                out.resolution.deleted,
                out.resolution.parked,
                out.resolution.stats.total
            ),
            (2, 1, 3)
        );
        assert_eq!(reports.last(), Some(&3));
        assert!(reports.windows(2).all(|pair| pair[0] < pair[1]));
    }
}
#[test]
fn resolves_in_row_id_order_whatever_the_input_order() {
    let refs = [
        reference(5, "helper", EdgeKind::Calls),
        reference(2, "helper", EdgeKind::Calls),
    ];
    for workers in [1, 4] {
        let out = resolve_cold_in_memory(&context(&refs), &refs, workers, 1, &mut |_| {}).unwrap();
        let lines: Vec<_> = out.resolved_edges.iter().map(|e| e.line).collect();
        assert_eq!(lines, [Some(2), Some(5)], "workers={workers}");
    }
}
