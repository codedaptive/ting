use blast_store_api::BlastNode;
use tool_support::queries_shared::{ChangeStatus, ChangedFile};

pub fn node(id: &str, path: &str, kind: &str, span: &str) -> BlastNode {
    BlastNode {
        id: id.into(),
        name: id.into(),
        path: path.into(),
        kind: kind.into(),
        span: span.into(),
    }
}
pub fn changed(path: &str) -> ChangedFile {
    ChangedFile {
        path: path.into(),
        status: ChangeStatus::Modified,
        old_path: None,
        ranges: vec![],
        hunks: vec![],
        ranges_unread: false,
    }
}
