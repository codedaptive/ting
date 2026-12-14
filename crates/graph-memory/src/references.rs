use crate::{MemoryGraph, Reference, Result, Rows};
use graph_api::ReferenceReads;
use graph_data::PREREQUISITE_KINDS;
use shared_model::{Language, Node, ReferenceKind, UnresolvedReference};

impl Rows {
    pub(super) fn pending(&self, after: i64, prerequisites: Option<bool>) -> impl Iterator<Item = &UnresolvedReference> {
        self
            .references
            .iter()
            .filter(|r| r.parked.is_none())
            .map(|r| &r.value)
            .filter(move |r| {
                r.row_id > Some(after)
                    && prerequisites
                        .is_none_or(|wanted| PREREQUISITE_KINDS.contains(&r.reference_kind.as_str()) == wanted)
            })
    }


    pub(super) fn insert_references(&mut self, references: &[UnresolvedReference]) {
        let mut id = self.references.last().and_then(|r| r.value.row_id).unwrap_or(0);
        for mut value in references.iter().cloned() {
            id += 1;
            value.row_id = Some(id);
            value.file_path.get_or_insert_with(String::new);
            value.language.get_or_insert(Language::Unknown);
            self.references.push(Reference { value, parked: None });
            self.content = self.revision;
        }
    }
}

impl ReferenceReads for MemoryGraph {
    fn references_from(&self, node_id: &str, kinds: &[ReferenceKind]) -> Result<Vec<UnresolvedReference>> {
        let mut found: Vec<_> = self
            .rows()
            .references
            .iter()
            .map(|r| &r.value)
            .filter(|r| r.from_node_id == node_id && kinds.contains(&r.reference_kind))
            .cloned()
            .collect();
        found.sort_by(|a, b| a.reference_name.cmp(&b.reference_name));
        Ok(found)
    }

    fn pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>> {
        Ok(self.rows().pending(after, prerequisites)
            .take(limit)
            .cloned()
            .collect())
    }

    fn failed_references_named(&self, tails: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>> {
        Ok(self.rows().paired(tails, false))
    }

    fn failed_references_from_nodes(&self, ids: &[&str], kinds: &[ReferenceKind]) -> Result<Vec<UnresolvedReference>> {
        let mut found: Vec<_> = self
            .rows()
            .references
            .iter()
            .filter(|r| r.parked.is_some())
            .map(|r| &r.value)
            .filter(|r| ids.contains(&r.from_node_id.as_str()) && kinds.contains(&r.reference_kind))
            .cloned()
            .collect();
        found.sort_by(|a, b| a.from_node_id.cmp(&b.from_node_id));
        Ok(found)
    }
}

impl graph_api::FailedReferenceReads for MemoryGraph {
    fn failed_references_with_full_name(&self, names: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>> {
        Ok(self.rows().paired(names, true))
    }
}

impl Rows {
    fn paired(&self, names: &[&str], full: bool) -> Vec<(UnresolvedReference, Node)> {
        let mut matches: Vec<_> = self.references.iter().filter_map(|r| {
            let tail = r.parked.as_deref()?;
            let key = if full { r.value.reference_name.as_str() } else { tail };
            if !names.contains(&key) {
                return None;
            }
            let (_, node) = self.nodes.iter().find(|(_, n)| n.id == r.value.from_node_id)?;
            Some((key, &r.value, node))
        }).collect();
        matches.sort_by_key(|&(key, reference, _)| (key, reference.row_id));
        matches.into_iter().map(|(_, r, n)| (r.clone(), n.clone())).collect()
    }
}
