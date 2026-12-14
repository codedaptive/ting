//! `OrphansStore` for `OrphansStoreOver`: the fork's SQL queries (store.ts `storeOn`) answered from `NodeReads`,
//! `EdgeReads` and `ReferenceReads`. Blast's two lookups go through tool-support's `store_over`.

use std::collections::{BTreeSet, HashMap};

use ::shared::{EdgeKind, Node, ReferenceKind};
use ::store::{EdgeReads, NodeReads, ReferenceReads, StoreError};
use tool_support::queries_shared::{store_over, BlastNode, BlastStore};

use super::as_strs::as_strs;
use super::failed_refs_over::failed_refs_over;
use super::incoming_uses_over::incoming_uses_over;
use super::OrphansStoreOver;
use tool_orphans_model::{FailedRef, IncomingUse, NodeDetail, OrphanNode, OrphansStore};

/// Edge kinds that make one type conform to another (fork `CONFORMANCE_KINDS`).
const CONFORMANCE_KINDS: [EdgeKind; 2] = [EdgeKind::Implements, EdgeKind::Extends];

impl<R: NodeReads + EdgeReads + ReferenceReads + ?Sized> OrphansStore for OrphansStoreOver<'_, R> {
    fn symbols_overlapping(&self, path: &str, start: u32, end: u32) -> Result<Vec<BlastNode>, StoreError> {
        store_over(self.reads).symbols_overlapping(path, start, end).map_err(Into::into)
    }

    fn nodes_by_ids(&self, ids: &[String]) -> Result<Vec<BlastNode>, StoreError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        store_over(self.reads).nodes_by_ids(ids).map_err(Into::into)
    }

    fn details(&self, ids: &[String]) -> Result<HashMap<String, NodeDetail>, StoreError> {
        Ok(nodes(self.reads, ids)?
            .into_iter()
            .map(|n| {
                (n.id, NodeDetail {
                    language: n.language.as_str().to_owned(),
                    start_column: n.start_column,
                    end_column: n.end_column,
                    visibility: n.visibility,
                    is_static: n.is_static,
                })
            })
            .collect())
    }

    fn incoming_uses(&self, target_ids: &[String]) -> Result<Vec<IncomingUse>, StoreError> {
        incoming_uses_over(self.reads, target_ids)
    }

    fn parents(&self, child_ids: &[String]) -> Result<HashMap<String, Vec<String>>, StoreError> {
        if child_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let edges = self.reads.edges_into(&as_strs(child_ids), &[EdgeKind::Contains])?;
        Ok(grouped(edges.into_iter().map(|e| (e.target, e.source))))
    }

    fn types_named(&self, names: &[String], kinds: &[&str]) -> Result<Vec<OrphanNode>, StoreError> {
        if kinds.is_empty() {
            return Ok(Vec::new());
        }
        // One read per distinct name, as the fork's `name IN (...)` matches each node once.
        let mut out = Vec::new();
        for name in names.iter().collect::<BTreeSet<_>>() {
            let named = self.reads.nodes_by_name(name)?;
            out.extend(named.into_iter().filter(|n| kinds.contains(&n.kind.as_str())).map(orphan_node));
        }
        Ok(out)
    }

    fn conformances(&self, source_ids: &[String]) -> Result<HashMap<String, Vec<String>>, StoreError> {
        if source_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let edges = self.reads.edges_out_of(&as_strs(source_ids), &CONFORMANCE_KINDS)?;
        Ok(grouped(edges.into_iter().map(|e| (e.source, e.target))))
    }

    fn member_names(&self, container_ids: &[String]) -> Result<HashMap<String, BTreeSet<String>>, StoreError> {
        if container_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let edges = self.reads.edges_out_of(&as_strs(container_ids), &[EdgeKind::Contains])?;
        let targets: Vec<String> = edges.iter().map(|e| e.target.clone()).collect();
        let names: HashMap<String, String> = nodes(self.reads, &targets)?.into_iter().map(|n| (n.id, n.name)).collect();
        let mut out: HashMap<String, BTreeSet<String>> = HashMap::new();
        // A member whose node is not in the index is dropped, as the fork's join drops it.
        for edge in edges {
            if let Some(name) = names.get(&edge.target) {
                out.entry(edge.source).or_default().insert(name.clone());
            }
        }
        Ok(out)
    }

    fn external_conformances(&self, node_ids: &[String]) -> Result<HashMap<String, Vec<String>>, StoreError> {
        if node_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let kinds = CONFORMANCE_KINDS.map(ReferenceKind::Edge);
        let refs = self.reads.failed_references_from_nodes(&as_strs(node_ids), &kinds)?;
        Ok(grouped(refs.into_iter().map(|r| (r.from_node_id, r.reference_name))))
    }

    fn failed_refs_named(&self, names: &[String]) -> Result<Vec<FailedRef>, StoreError> {
        failed_refs_over(self.reads, names)
    }
}

/// The index's nodes for `ids`; none asked, none read.
fn nodes<R: NodeReads + ?Sized>(reads: &R, ids: &[String]) -> Result<Vec<Node>, StoreError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    Ok(reads.nodes_by_ids(&as_strs(ids))?)
}

/// The values of `pairs` listed under their keys, in read order.
fn grouped(pairs: impl Iterator<Item = (String, String)>) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    for (key, value) in pairs {
        out.entry(key).or_default().push(value);
    }
    out
}

fn orphan_node(n: Node) -> OrphanNode {
    OrphanNode {
        kind: n.kind.as_str().to_owned(),
        language: n.language.as_str().to_owned(),
        id: n.id,
        name: n.name,
        path: n.file_path,
        start_line: n.start_line,
        end_line: n.end_line,
        start_column: n.start_column,
        end_column: n.end_column,
    }
}
