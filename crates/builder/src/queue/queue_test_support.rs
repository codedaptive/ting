use super::{JobKind, QueuedJob};

pub(super) fn job(id: &str, kind: JobKind, root: &str) -> QueuedJob {
    QueuedJob {
        id: id.to_string(),
        kind,
        root: root.to_string(),
        folder: None,
        paths: Vec::new(),
        also_roots: Vec::new(),
        attempt: 0,
        not_before_ms: 0,
    }
}
