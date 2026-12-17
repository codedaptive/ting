//! File-existence checks in 11 groups / 14 integration tests.
//! Public StoreContext reads join resolve-base to a real Store file catalogue and real root-relative files.

pub(crate) mod disk;
pub(crate) mod known_files;

use ::resolve_base_store::StoreContext;
use crate::support::TempStore;
use ::shared_model::{FileRecord, Language};
use ::graph_data::StoreBatch;

// Only file catalogue rows are needed: these cases do not fabricate any nodes, references or edges.
fn indexed(paths: &[&str]) -> TempStore {
    let t = crate::support::temp_store("rit-fileexists-groups");
    let files: Vec<_> = paths
        .iter()
        .map(|path| FileRecord {
            path: (*path).into(),
            content_hash: "h".into(),
            language: Language::Typescript,
            size: 1,
            modified_at: 0,
            indexed_at: 0,
            node_count: 0,
            errors: None,
            generated: None,
        })
        .collect();
    t.store
        .write_batch(&StoreBatch {
            files: &files,
            ..StoreBatch::default()
        })
        .unwrap();
    t
}

fn file_exists_hits(ctx: &StoreContext<'_>) -> u64 {
    ctx.profile()
        .methods
        .get("file_exists")
        .map_or(0, |counts| counts.memo_hits)
}

fn disk_probes(ctx: &StoreContext<'_>) -> u64 {
    ctx.profile()
        .reads
        .get("disk:is_file")
        .map_or(0, |counts| counts.calls)
}
