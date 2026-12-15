//! `follow_sync_frameworks`: record the frameworks a sync detected against the last full index's.

use crate::follow_detected_frameworks::follow_detected_frameworks;
use graph_api::{MetadataWrites, SyncReads};
use crate::{FRAMEWORKS_AT_INDEX_KEY, FRAMEWORKS_SINCE_INDEX_KEY};

/// The metadata half of the fork's `followDetectedFrameworks` (`4fdda779`, `src/index.ts`:1065-1078); its resolver
/// re-initialization (:1067-1068) has no counterpart, as each Tessera resolution step starts from a fresh
/// `StoreContext` over the store. For the names a sync detected: reads
/// `FRAMEWORKS_AT_INDEX_KEY` and `FRAMEWORKS_SINCE_INDEX_KEY` and writes the value `follow_detected_frameworks`
/// returns, stamped `indexed_at`. A sync that did not detect (`detected` is `None`) writes nothing, as the fork calls
/// it only when the sync detected (:1250). A read or write error is ignored, as the fork's "metadata is advisory"
/// (:1078).
pub fn follow_sync_frameworks(store: &(impl SyncReads + MetadataWrites), detected: Option<&[String]>, indexed_at: i64) {
    let Some(detected) = detected else {
        return;
    };
    let (Ok(at_index), Ok(since)) =
        (store.metadata(FRAMEWORKS_AT_INDEX_KEY), store.metadata(FRAMEWORKS_SINCE_INDEX_KEY))
    else {
        return;
    };
    if let Some(value) = follow_detected_frameworks(detected, at_index.as_deref(), since.as_deref()) {
        // 4fdda779 src/index.ts:1075-1076: written only when it differs from the stored value.
        let _ = store.set_metadata(FRAMEWORKS_SINCE_INDEX_KEY, &value, indexed_at);
    }
}
