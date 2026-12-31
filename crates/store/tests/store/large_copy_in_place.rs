use std::collections::BTreeSet;

use shared::{EdgeKind, ReferenceKind, UnresolvedReference};
use store::layer_file::OverrideCause;
use store::{HideCauses, LayeredStore, ReferenceWrites, Store, StoreBatch};

use crate::rows::{file, node, reference};
use crate::temp_dir::TempDir;

const PARKED: usize = 30_300;
const PENDING: usize = 300;
const PAGE: usize = 1_000;

type Row = (i64, String, u32, u32, &'static str);

fn pages(store: &Store, prerequisites: Option<bool>, count: usize) -> Vec<UnresolvedReference> {
    let mut after = 0;
    let mut all = Vec::new();
    loop {
        let page = store.pending_references_after(after, PAGE, prerequisites).unwrap();
        if page.is_empty() {
            assert_eq!(all.len(), count);
            break;
        }
        assert!(page.len() <= PAGE);
        for row in &page {
            let id = row.row_id.unwrap();
            assert!(id > after, "row ids and cursors must strictly ascend");
            after = id;
        }
        all.extend(page);
        assert!(all.len() <= count);
    }
    all
}

fn row_set(rows: &[UnresolvedReference]) -> BTreeSet<Row> {
    rows.iter()
        .map(|row| (row.row_id.unwrap(), row.reference_name.clone(), row.line, row.column, "pending"))
        .collect()
}

fn seed(store: &Store) -> Vec<UnresolvedReference> {
    let mut refs = Vec::new();
    let mut nodes = Vec::new();
    let mut files = Vec::new();
    for f in 0..3 {
        let path = format!("file{f}.rs");
        let id = format!("node{f}");
        files.push(file(&path, &id));
        nodes.push(node(&id, &id, &path, 1));
        for i in 0..10_200 {
            let mut row = reference(&id, if i < 10_100 { "pkg.retry" } else { "pkg.stay" }, &path);
            row.line = u32::try_from(f * 10_200 + i + 1).unwrap();
            row.column = u32::try_from(i % 7 + 1).unwrap();
            if i % 2 == 0 {
                row.reference_kind = ReferenceKind::Edge("imports".parse::<EdgeKind>().unwrap());
            }
            refs.push(row);
        }
    }
    store.write_batch(&StoreBatch { nodes: &nodes, files: &files, references: &refs, ..Default::default() }).unwrap();
    let rows = pages(store, None, PARKED + PENDING);
    for (actual, input) in rows.iter().zip(&refs) {
        assert_eq!((&actual.reference_name, actual.line, actual.column), (&input.reference_name, input.line, input.column));
    }
    let failed: Vec<_> = rows.iter().filter(|row| row.reference_name == "pkg.retry").cloned().collect();
    assert_eq!(store.park_references(&failed, &HideCauses::new()).unwrap(), PARKED);
    assert_eq!(store.pending_references_count().unwrap(), PENDING);
    rows
}

#[test]
fn large_copy_in_place_requeue_and_resolve_pages() {
    let dir = TempDir::new("large-copy-in-place");
    let base = Store::open_writer(&dir.index()).unwrap();
    let plain = Store::open_writer(&dir.join("plain.db")).unwrap();
    let base_rows = seed(&base);
    let plain_rows = seed(&plain);
    assert_eq!(row_set(&base_rows), row_set(&plain_rows));

    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    assert_eq!(plain.requeue_parked_references(Some(&["retry"])).unwrap(), PARKED);
    assert_eq!(ReferenceWrites::requeue_parked_references(&layer, Some(&["retry"])).unwrap(), PARKED);
    let handle = layer.into_store();

    for (prerequisites, count) in [(None, 30_600), (Some(true), 15_300), (Some(false), 15_300)] {
        let expected = pages(&plain, prerequisites, count);
        let actual = pages(&handle, prerequisites, count);
        assert_eq!(row_set(&actual), row_set(&expected));
        let expected_input: Vec<_> = base_rows.iter().filter(|row| {
            prerequisites.map_or(true, |prereq| (row.reference_kind == ReferenceKind::Edge("imports".parse().unwrap())) == prereq)
        }).cloned().collect();
        assert_eq!(row_set(&expected), row_set(&expected_input));
    }

    let selected = pages(&plain, None, PARKED + PENDING);
    let mut removed = BTreeSet::new();
    for page in selected[..2 * PAGE].chunks(PAGE) {
        let resolved: Vec<_> = page[..PAGE / 2].iter().map(|row| row.row_id.unwrap()).collect();
        let failed = &page[PAGE / 2..];
        removed.extend(page.iter().map(|row| row.row_id.unwrap()));
        let causes: HideCauses<i64> = page.iter().map(|row| (row.row_id.unwrap(), BTreeSet::from([OverrideCause::Name(row.reference_name.clone())]))).collect();
        let report = handle.persist_resolve_batch(&[], &resolved, failed, &causes).unwrap();
        assert_eq!((report.deleted, report.parked), (500, 500));
    }
    let expected: BTreeSet<_> = row_set(&base_rows).into_iter().filter(|row| !removed.contains(&row.0)).collect();
    let actual = pages(&handle, None, 28_600);
    assert_eq!(row_set(&actual), expected);
    assert_eq!(handle.pending_references_count().unwrap(), 28_600);
}
