//! `resolve_store_references_with_progress`: reports come from inside a batch, at every 100th reference tried below
//! the batch's end, and after each persisted batch; each is the references tried so far, both phases counted
//! together, so the counts are cumulative and strictly rise; the run's result is `resolve_store_references`'s.

use ::resolve_store_driver::{resolve_store_references, resolve_store_references_with_progress};
use ::resolve_base_store::StoreContext;
use crate::support::TempStore;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::UnresolvedReference;
use ::graph_data::StoreBatch;

fn reference(name: &str, kind: EdgeKind) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "nobody".into(),
        reference_name: name.into(),
        reference_kind: kind.into(),
        line: 1,
        column: 0,
        file_path: Some("a.ts".into()),
        language: Some(Language::Typescript),
        candidates: None,
        row_id: None,
    }
}

/// One prerequisite and three calls, none of which resolves.
fn project() -> TempStore {
    let t = crate::support::temp_store("store-progress");
    let references = [
        reference("a", EdgeKind::Calls),
        reference("Base", EdgeKind::Extends),
        reference("b", EdgeKind::Calls),
        reference("c", EdgeKind::Calls),
    ];
    let batch = StoreBatch {
        references: &references,
        ..StoreBatch::default()
    };
    t.store.write_batch(&batch).expect("write");
    t
}

pub(crate) mod integration {
    use super::*;

    pub(crate) const CASES: &[crate::Case] = &[
        ("rit_each_batch_reports_the_references_tried_so_far", || {
            let t = project();
            let ctx = StoreContext::new(&t.store, t.root());
            let mut reports = Vec::new();
            let run = resolve_store_references_with_progress(&resolve_store_parallel::store_writer(&t.store), &ctx, None, 2, &mut |n| {
                reports.push(n)
            })
            .expect("resolve");
            // The prerequisite phase is one batch of one; the rest two batches of two and one.
            assert_eq!(reports, [1, 3, 4]);
            assert_eq!(run.stats.total, 4);
        }),
        ("rit_the_result_is_the_one_without_progress", || {
            let (t, u) = (project(), project());
            let with = resolve_store_references_with_progress(
                &resolve_store_parallel::store_writer(&t.store),
                &StoreContext::new(&t.store, t.root()),
                None,
                3,
                &mut |_| {},
            );
            let without =
                resolve_store_references(&resolve_store_parallel::store_writer(&u.store), &StoreContext::new(&u.store, u.root()), None, 3);
            assert_eq!(with.expect("with"), without.expect("without"));
        }),
    ];
}
