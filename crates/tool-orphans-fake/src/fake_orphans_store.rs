use std::collections::{BTreeSet, HashMap};
use tool_orphans_model::{FailedRef, IncomingUse, NodeDetail, OrphanNode, OrphansStore, NOT_A_USE};
use graph_data::GraphError;

/// Orphan queries over declarations, relationships and per-path index results.
#[derive(Default)]
pub struct FakeStore {
    pub hashes: HashMap<String, Result<String, GraphError>>,
    pub nodes: Vec<OrphanNode>,
    /// Full-node batches requested after selecting line spans.
    pub node_reads: std::cell::RefCell<Vec<Vec<String>>>,
    /// All edges, including containment and conformance.
    pub uses: Vec<IncomingUse>,
    pub failed: Vec<FailedRef>,
}

/// A declaration spanning the supplied inclusive line range.
pub fn node(id: &str, name: &str, kind: &str, path: &str, start: u32, end: u32, language: &str) -> OrphanNode {
    OrphanNode { id: id.into(), name: name.into(), kind: kind.into(), path: path.into(), start_line: start, end_line: end, start_column: 0, end_column: 80, language: language.into() }
}

/// A use with no explicit call site, falling back to the caller’s first line.
pub fn edge(source: &str, target: &str, source_path: &str, target_path: &str, kind: &str, start: u32, end: u32) -> IncomingUse {
    IncomingUse { source: source.into(), target: target.into(), target_path: target_path.into(), kind: kind.into(), line: start, recorded_line: None, column: None, metadata: None, source_name: source.into(), source_path: source_path.into(), source_start: start, source_end: end, source_start_column: 0, source_end_column: 80 }
}

impl FakeStore {
    /// Add a structural edge using the source declaration's location when available.
    pub fn relate(&mut self, source: &str, target: &str, kind: &str) {
        let from = self.nodes.iter().find(|n| n.id == source);
        let to = self.nodes.iter().find(|n| n.id == target);
        let mut relation = edge(source, target, from.map_or("", |n| &n.path), to.map_or("", |n| &n.path),
            kind, from.map_or(0, |n| n.start_line), from.map_or(0, |n| n.end_line));
        if let Some(n) = from {
            relation.source_name.clone_from(&n.name);
            relation.source_start_column = n.start_column;
            relation.source_end_column = n.end_column;
        }
        self.uses.push(relation);
    }
}

impl OrphansStore for FakeStore {
    fn indexed_hash(&self, path: &str) -> Result<Option<String>, GraphError> {
        self.hashes.get(path).cloned().transpose()
    }
    fn symbols_overlapping(&self, path: &str, start: u32, end: u32) -> Result<Vec<OrphanNode>, GraphError> {
        let mut seeds: Vec<_> = self.nodes.iter()
            .filter(|n| n.path == path && n.start_line <= end && n.end_line >= start)
            .filter(|n| !matches!(n.kind.as_str(), "file" | "import" | "export" | "parameter" | "route"))
            .cloned().map(|mut n| {
                n.start_column = 0;
                n.end_column = u32::MAX;
                n.language.clear();
                n
            }).collect();
        seeds.sort_by(|a, b| {
            a.start_line.cmp(&b.start_line).then_with(|| b.end_line.cmp(&a.end_line)).then_with(|| a.id.cmp(&b.id))
        });
        Ok(seeds)
    }
    fn nodes_by_ids(&self, ids: &[String]) -> Result<Vec<OrphanNode>, GraphError> {
        self.node_reads.borrow_mut().push(ids.to_vec());
        Ok(self.nodes.iter().filter(|n| ids.contains(&n.id)).cloned().collect())
    }
    fn details(&self, ids: &[String]) -> Result<HashMap<String, NodeDetail>, GraphError> {
        Ok(self.nodes.iter().filter(|n| ids.contains(&n.id)).map(|n| (n.id.clone(), {
            NodeDetail { language: n.language.clone(), start_column: n.start_column, end_column: n.end_column, visibility: None, is_static: None }
        })).collect())
    }
    fn incoming_uses(&self, ids: &[String]) -> Result<Vec<IncomingUse>, GraphError> {
        Ok(self.uses.iter().filter(|e| ids.contains(&e.target) && !NOT_A_USE.contains(&e.kind.as_str())).cloned().collect())
    }
    fn parents(&self, ids: &[String]) -> Result<HashMap<String, Vec<String>>, GraphError> {
        let mut parents = HashMap::<_, Vec<_>>::new();
        for e in &self.uses {
            if e.kind == "contains" && ids.contains(&e.target) {
                parents.entry(e.target.clone()).or_default().push(e.source.clone());
            }
        }
        Ok(parents)
    }
    fn types_named(&self, names: &[String], kinds: &[&str]) -> Result<Vec<OrphanNode>, GraphError> {
        Ok(self.nodes.iter().filter(|n| names.contains(&n.name) && kinds.contains(&n.kind.as_str())).cloned().collect())
    }
    fn conformances(&self, ids: &[String]) -> Result<HashMap<String, Vec<String>>, GraphError> {
        let mut bases = HashMap::<_, Vec<_>>::new();
        for e in &self.uses {
            if matches!(e.kind.as_str(), "implements" | "extends") && ids.contains(&e.source) {
                bases.entry(e.source.clone()).or_default().push(e.target.clone());
            }
        }
        Ok(bases)
    }
    fn member_names(&self, ids: &[String]) -> Result<HashMap<String, BTreeSet<String>>, GraphError> {
        let mut members = HashMap::<_, BTreeSet<_>>::new();
        for e in self.uses.iter().filter(|e| e.kind == "contains" && ids.contains(&e.source)) {
            if let Some(n) = self.nodes.iter().find(|n| n.id == e.target) {
                members.entry(e.source.clone()).or_default().insert(n.name.clone());
            }
        }
        Ok(members)
    }
    fn external_conformances(&self, ids: &[String]) -> Result<HashMap<String, Vec<String>>, GraphError> {
        let mut bases = HashMap::<_, Vec<_>>::new();
        for r in &self.failed {
            if matches!(r.reference_kind.as_str(), "implements" | "extends") && ids.contains(&r.from_node) {
                bases.entry(r.from_node.clone()).or_default().push(r.reference_name.clone());
            }
        }
        Ok(bases)
    }
    fn failed_refs_named(&self, names: &[String]) -> Result<Vec<FailedRef>, GraphError> { Ok(self.failed.iter().filter(|r| names.contains(&r.name_tail)).cloned().collect()) }
}

/// A failed extends reference at the start of the declaring type.
pub fn unresolved_base(node: &OrphanNode, name: &str) -> FailedRef {
    FailedRef {
        name_tail: name.rsplit("::").next().unwrap_or(name).into(),
        reference_kind: "extends".into(), language: node.language.clone(),
        path: node.path.clone(), line: node.start_line, from_node: node.id.clone(),
        reference_name: name.into(), from_path: node.path.clone(),
        from_start: node.start_line, from_end: node.end_line,
        from_start_column: node.start_column, from_end_column: node.end_column,
    }
}
