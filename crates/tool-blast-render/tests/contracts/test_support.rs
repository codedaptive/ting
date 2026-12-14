use blast_store_api::BlastNode;
use tool_blast_radius::{BlastReport, Impacted, Module};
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
pub fn report() -> BlastReport {
    BlastReport {
        basis: "HEAD".into(),
        depth: None,
        changed: vec![],
        unindexed: vec![],
        deleted: vec![],
        seeds: vec![],
        impacted: vec![],
        modules: vec![],
        test_modules: vec![],
        areas: vec![],
        strict: false,
        outside_focus: None,
    }
}
pub fn hit(id: &str, path: &str) -> Impacted {
    Impacted {
        node: node(id, path, "function", "L1-L2"),
        relation: "calls".into(),
        depth: 1,
        questionable: false,
    }
}
pub fn module(label: &str, symbols: Vec<Impacted>) -> Module {
    let mut files: Vec<String> = symbols.iter().map(|s| s.node.path.clone()).collect();
    files.sort();
    files.dedup();
    Module {
        label: label.into(),
        key: label.into(),
        files,
        symbols,
        from: vec![],
    }
}
