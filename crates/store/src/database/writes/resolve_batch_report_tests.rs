// codechi:test zit
//! `ResolveBatchReport`: value semantics and count fields.

use super::{BatchReport, ResolveBatchReport};

fn report() -> ResolveBatchReport {
    ResolveBatchReport {
        written: BatchReport {
            nodes: 1,
            nodes_skipped: 2,
            edges: 3,
            duplicate_edges: 4,
            references: 5,
            files: 6,
        },
        deleted: 7,
        parked: 8,
    }
}

#[test]
fn zut_default_has_zero_for_every_count() {
    let value = ResolveBatchReport::default();
    assert_eq!(
        value,
        ResolveBatchReport {
            written: BatchReport {
                nodes: 0,
                nodes_skipped: 0,
                edges: 0,
                duplicate_edges: 0,
                references: 0,
                files: 0,
            },
            deleted: 0,
            parked: 0,
        }
    );
    assert_eq!(
        (value.written.nodes, value.written.nodes_skipped, value.written.edges,
         value.written.duplicate_edges, value.written.references, value.written.files,
         value.deleted, value.parked),
        (0, 0, 0, 0, 0, 0, 0, 0)
    );
}

#[test]
fn zut_construction_keeps_each_count() {
    let value = report();
    assert_eq!(
        (value.written.nodes, value.written.nodes_skipped, value.written.edges,
         value.written.duplicate_edges, value.written.references, value.written.files,
         value.deleted, value.parked),
        (1, 2, 3, 4, 5, 6, 7, 8)
    );
}

#[test]
fn zut_copy_and_clone_keep_every_count() {
    let original = report();
    let copied = original;
    let cloned = original.clone();
    assert_eq!(copied, report());
    assert_eq!(cloned, report());
    // `original` is still usable after the move-like `let`, which compiles only because the type is `Copy`.
    assert_eq!(original, report());
}

#[test]
fn zut_equality_distinguishes_written() {
    let value = report();
    let mut other = value;
    other.written.nodes = 9;
    assert_ne!(value, other);
}

#[test]
fn zut_equality_distinguishes_deleted() {
    let value = report();
    let mut other = value;
    other.deleted = 9;
    assert_ne!(value, other);
}

#[test]
fn zut_equality_distinguishes_parked() {
    let value = report();
    let mut other = value;
    other.parked = 9;
    assert_ne!(value, other);
}

#[test]
fn zut_debug_names_the_fields() {
    let debug = format!("{:?}", report());
    for name in ["written", "nodes", "nodes_skipped", "edges", "duplicate_edges", "references", "files", "deleted", "parked"] {
        assert!(debug.contains(&format!(" {name}:")), "missing {name} in {debug}");
    }
}

#[test]
fn zut_report_implements_eq() {
    fn requires_eq<T: Eq>() {}
    requires_eq::<ResolveBatchReport>();
}
