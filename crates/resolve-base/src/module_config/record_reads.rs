use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use super::recording_context::RecordingContext;
use super::recording_source::RecordingSource;
use crate::context::ResolutionContext;

pub(super) fn record_reads(
    ctx: &dyn ResolutionContext,
    run: impl FnOnce(&dyn ResolutionContext),
) -> BTreeSet<String> {
    let read = Arc::new(Mutex::new(BTreeSet::new()));
    let source = ctx
        .file_source()
        .zip(ctx.project_root())
        .map(|(inner, root)| RecordingSource {
            inner,
            root,
            read: Arc::clone(&read),
        });
    run(&RecordingContext {
        inner: ctx,
        read: Arc::clone(&read),
        source,
    });
    let mut recorded = read.lock().unwrap_or_else(PoisonError::into_inner);
    std::mem::take(&mut *recorded)
}
