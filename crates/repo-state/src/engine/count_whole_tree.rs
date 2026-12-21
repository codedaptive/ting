use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use super::classify_candidate::classify_candidate;
use super::content_memo::ContentMemo;
use super::folder_memo::FolderMemo;
use super::tracked_rows::tracked_rows;
use super::whole_tree_candidates::whole_tree_candidates;
use super::PendingChangeCounts;
use ::shared::FileRecord;
use ::source_files::ScanConfig;

pub(super) fn count_whole_tree(
    root: &Path,
    files: Vec<FileRecord>,
    scan: &ScanConfig,
    left_out: &HashSet<String>,
    workers: usize,
) -> PendingChangeCounts {
    let (tracked, stamps) = tracked_rows(files);
    let (mut candidates, _) = whole_tree_candidates(root, tracked, scan);
    candidates.retain(|c| !left_out.contains(&c.path));
    let threads = workers.min(candidates.len().div_ceil(256)).max(1);
    let memo = FolderMemo::global().get(root);
    let cursor = AtomicUsize::new(0);
    let classify = || {
        let mut entries = Vec::new();
        let mut counts = PendingChangeCounts::default();
        while let Some(chunk) = candidates.chunks(16).nth(cursor.fetch_add(1, Ordering::Relaxed)) {
            for c in chunk {
                let (change, entry) = classify_candidate(root, c, &stamps, Some(&memo));
                counts.include(change);
                if let Some(entry) = entry {
                    entries.push((c.path.clone(), entry));
                }
            }
        }
        (counts, entries)
    };
    let (total, entries) = thread::scope(|scope| {
        let handles: Vec<_> = (1..threads).map(|_| scope.spawn(classify)).collect();
        let (mut total, mut entries) = classify();
        for handle in handles {
            let (counts, kept) = handle.join().unwrap_or_else(|e| std::panic::resume_unwind(e));
            entries.extend(kept);
            total.added += counts.added;
            total.modified += counts.modified;
            total.removed += counts.removed;
        }
        (total, entries)
    });
    FolderMemo::global().replace(root, ContentMemo(entries.into_iter().collect()));
    total
}
