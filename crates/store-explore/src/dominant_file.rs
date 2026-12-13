use crate::compute_dominant_file;
use persistence_kit::RowStore;
use persistence_kit::StoragePredicate;
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::PoisonError;
use store_connection::Database;
use store_kit::StoreError;
use store_query::projected;
use store_query::text_column;
use store_types::DominantFileResult;

/// `dominant_file`: the complete store-owned dominant-file heuristic, with its reader memo.
pub fn dominant_file(db: &Database) -> Result<Option<DominantFileResult>, StoreError> {
    if db.writable {
        return compute_dominant_file(db);
    }
    let memo = || db.dominant_file_memo.lock().unwrap_or_else(PoisonError::into_inner);
    loop {
        let generation = db.memo_generation.load(Ordering::SeqCst);
        let revision = db.revision()?;
        if let Some((stamp, value)) = &*memo() {
            if *stamp == revision {
                return Ok(value.clone());
            }
        }
        let value = compute_dominant_file(db)?;
        // The Kit splits the aggregate and flag probes into reads. Do not retain a mixed-commit answer:
        // retry when a writer committed between the first revision read and the completed computation.
        if db.revision()? == revision {
            let mut memo = memo();
            // A reconnect since this read began has dropped the memo; this answer must not refill it.
            if db.memo_generation.load(Ordering::SeqCst) == generation {
                *memo = Some((revision, value.clone()));
            }
            return Ok(value);
        }
    }
}

/// The Kit has no joins/aggregate expressions: read the edges once first, build one id-to-path map, and count.
/// Aggregation is linear in nodes plus edges, followed by sorting the file counts; sampled SQLite statistics
/// cannot create a quadratic node-pair join. Missing endpoints and cross-file edges are excluded; all kinds count.
pub(crate) fn dominant_file_candidates(rows: &dyn RowStore) -> Result<Vec<(String, usize)>, StoreError> {
    let edges = projected(rows, "edges", &["source", "target"], &StoragePredicate::IsTrue)?;
    let nodes = projected(rows, "nodes", &["id", "file_path"], &StoragePredicate::IsTrue)?;
    let mut paths = HashMap::with_capacity(nodes.len());
    for node in &nodes {
        paths.insert(text_column(node, "id")?, text_column(node, "file_path")?);
    }
    let mut counts = HashMap::new();
    for edge in &edges {
        let source = paths.get(text_column(edge, "source")?);
        let target = paths.get(text_column(edge, "target")?);
        if let (Some(source), Some(target)) = (source, target) {
            if source == target {
                *counts.entry((*source).to_string()).or_insert(0usize) += 1;
            }
        }
    }
    let mut ranked: Vec<_> = counts.into_iter().collect();
    ranked.sort_unstable_by(|(left, a), (right, b)| b.cmp(a).then_with(|| left.cmp(right)));
    Ok(ranked)
}
