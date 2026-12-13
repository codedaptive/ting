use std::collections::{BTreeSet, HashMap};
use crate::{FailedRef, IncomingUse, NodeDetail, OrphanNode, OrphansStore};
use store::StoreError;
use tool_support::queries_shared::{BlastNode, ChangedFile, ChangeStatus, LineRange};

#[derive(Default)]
pub struct FakeStore {
    pub nodes: Vec<OrphanNode>,
    pub uses: Vec<IncomingUse>,
    pub parents: HashMap<String, Vec<String>>,
    pub conformances: HashMap<String, Vec<String>>,
    pub members: HashMap<String, BTreeSet<String>>,
    pub external: HashMap<String, Vec<String>>,
    pub failed: Vec<FailedRef>,
}

pub fn node(id: &str, name: &str, kind: &str, path: &str, start: u32, end: u32, language: &str) -> OrphanNode {
    OrphanNode { id: id.into(), name: name.into(), kind: kind.into(), path: path.into(), start_line: start, end_line: end, start_column: 0, end_column: 80, language: language.into() }
}

pub fn file(path: &str, status: ChangeStatus, ranges: &[(u32, u32)]) -> ChangedFile {
    ChangedFile { path: path.into(), status, old_path: None, ranges: ranges.iter().map(|&(start, end)| LineRange { start, end, deletion: false }).collect(), hunks: vec![], ranges_unread: false }
}

pub fn edge(source: &str, target: &str, source_path: &str, target_path: &str, kind: &str, start: u32, end: u32) -> IncomingUse {
    IncomingUse { source: source.into(), target: target.into(), target_path: target_path.into(), kind: kind.into(), line: start, recorded_line: None, column: None, metadata: None, source_name: source.into(), source_path: source_path.into(), source_start: start, source_end: end, source_start_column: 0, source_end_column: 80 }
}

pub fn blast(n: &OrphanNode) -> BlastNode {
    BlastNode { id: n.id.clone(), name: n.name.clone(), kind: n.kind.clone(), path: n.path.clone(), span: format!("L{}-L{}", n.start_line, n.end_line) }
}

fn select<T: Clone>(map: &HashMap<String, T>, ids: &[String]) -> HashMap<String, T> {
    ids.iter().filter_map(|id| map.get(id).map(|v| (id.clone(), v.clone()))).collect()
}

impl OrphansStore for FakeStore {
    fn symbols_overlapping(&self, path: &str, start: u32, end: u32) -> Result<Vec<BlastNode>, StoreError> {
        Ok(self.nodes.iter().filter(|n| n.path == path && n.start_line <= end && n.end_line >= start).map(blast).collect())
    }
    fn nodes_by_ids(&self, ids: &[String]) -> Result<Vec<BlastNode>, StoreError> {
        Ok(self.nodes.iter().filter(|n| ids.contains(&n.id)).map(blast).collect())
    }
    fn details(&self, ids: &[String]) -> Result<HashMap<String, NodeDetail>, StoreError> {
        Ok(self.nodes.iter().filter(|n| ids.contains(&n.id)).map(|n| (n.id.clone(), {
            NodeDetail { language: n.language.clone(), start_column: n.start_column, end_column: n.end_column, visibility: None, is_static: None }
        })).collect())
    }
    fn incoming_uses(&self, ids: &[String]) -> Result<Vec<IncomingUse>, StoreError> {
        Ok(self.uses.iter().filter(|e| ids.contains(&e.target)).cloned().collect())
    }
    fn parents(&self, ids: &[String]) -> Result<HashMap<String, Vec<String>>, StoreError> { Ok(select(&self.parents, ids)) }
    fn types_named(&self, names: &[String], kinds: &[&str]) -> Result<Vec<OrphanNode>, StoreError> {
        Ok(self.nodes.iter().filter(|n| names.contains(&n.name) && kinds.contains(&n.kind.as_str())).cloned().collect())
    }
    fn conformances(&self, ids: &[String]) -> Result<HashMap<String, Vec<String>>, StoreError> { Ok(select(&self.conformances, ids)) }
    fn member_names(&self, ids: &[String]) -> Result<HashMap<String, BTreeSet<String>>, StoreError> { Ok(select(&self.members, ids)) }
    fn external_conformances(&self, ids: &[String]) -> Result<HashMap<String, Vec<String>>, StoreError> { Ok(select(&self.external, ids)) }
    fn failed_refs_named(&self, names: &[String]) -> Result<Vec<FailedRef>, StoreError> { Ok(self.failed.iter().filter(|r| names.contains(&r.name_tail)).cloned().collect()) }
}
