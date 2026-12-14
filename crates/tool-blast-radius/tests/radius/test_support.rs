use tool_support_diff::{ChangeStatus, ChangedFile};
use shared_model::Node;

pub fn node(id: &str, path: &str, kind: &str, span: &str) -> Node {
    let (start, end) = span.split_once('-').unwrap();
    let id = if kind == "file" { format!("file:{path}") } else { id.to_owned() };
    let mut node = project_fake::node(&id, &id, kind, "rust", path, start[1..].parse().unwrap());
    node.end_line = end[1..].parse().unwrap();
    node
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
