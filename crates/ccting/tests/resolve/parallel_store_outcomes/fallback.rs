// codechi:test rit
use super::*;

fn remove_reader_path(t: &TempStore) {
    // Rename only this fixture's own directory; the open writer and its WAL stay together.
    let path = t.store.path();
    let parent = path.parent().unwrap();
    std::fs::rename(parent, parent.with_file_name("detached-index")).unwrap();
    assert!(!path.exists());
    assert!(::store::Store::open_reader(path).is_err());
    assert!(
        t.store.counts().unwrap().pending_references > 0,
        "writer remains usable"
    );
}

#[test]
fn rit_public_driver_resolves_when_its_reader_database_path_is_absent() {
    let baseline = mixed("missing-reader-baseline");
    let expected = sequential(&baseline, 7);
    assert_mixed(&baseline, &expected);
    let t = mixed("missing-reader-driver");
    remove_reader_path(&t);
    let (actual, reports) = parallel(&t, 2, 1, 0, 7);
    assert_eq!(actual, expected);
    assert_mixed(&t, &actual);
    assert_progress(&reports, 4);
    // No assertion on private ResolverPool::start(None), OpenFailed or channel state.
}

#[test]
fn rit_public_driver_parks_every_unresolved_row_when_no_reader_can_open() {
    let refs: Vec<_> = (1..=1_000)
        .map(|line| reference("caller", "ghost", EdgeKind::Calls, line))
        .collect();
    let t = seed("missing-reader-parking", &refs);
    remove_reader_path(&t);
    let (out, reports) = parallel(&t, 2, 1, 0, 1_000);
    assert_eq!(
        (out.stats.total, out.stats.unresolved, out.parked),
        (1_000, 1_000, 1_000)
    );
    assert_eq!(
        (out.edges, out.deleted, out.counts.pending_references),
        (0, 0, 0)
    );
    assert_eq!(
        t.store
            .references_from("caller", &[EdgeKind::Calls.into()])
            .unwrap()
            .len(),
        1_000
    );
    assert_progress(&reports, 1_000);
}
