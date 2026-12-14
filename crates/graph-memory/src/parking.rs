use crate::{MemoryGraph, Result, Rows};
use graph_api::ReferenceWrites;
use graph_data::{receiver_name, retryable_ids, EdgeKey, ReferenceKey};
use shared_model::{Language, UnresolvedReference};
use std::collections::{BTreeMap, BTreeSet};
use reference_data::{member_tail, reference_name_tail};

impl Rows {
    fn reopen(&mut self, mut keep: impl FnMut(&UnresolvedReference, &str) -> bool) -> usize {
        let mut count = 0;
        for row in &mut self.references {
            if row.parked.as_deref().is_some_and(|tail| keep(&row.value, tail)) {
                row.parked = None;
                count += 1;
                self.content = self.revision;
            }
        }
        count
    }

    fn retry(&mut self, names: &[&str], ceiling: usize, modules: usize) -> usize {
        let mut groups: [BTreeMap<String, Vec<i64>>; 3] = Default::default();
        let mut receivers: BTreeMap<&str, Vec<i64>> = BTreeMap::new();
        for row in &self.references {
            let Some(tail) = row.parked.as_deref() else { continue };
            let id = row.value.row_id.unwrap();
            let name = row.value.reference_name.as_str();
            if names.contains(&tail) {
                groups[0].entry(tail.into()).or_default().push(id);
            }
            if tail.starts_with("module:") {
                if names.contains(&name) {
                    groups[1].entry(name.into()).or_default().push(id);
                }
                if let Some((receiver, _)) = name.split_once('.') {
                    let member = member_tail(name);
                    if names.contains(&member) {
                        groups[2].entry(member.into()).or_default().push(id);
                    }
                    if receiver_name(receiver) && names.contains(&receiver) {
                        receivers.entry(receiver).or_default().push(id);
                    }
                }
            }
        }
        let mut ids = retryable_ids(&groups, ceiling, modules);
        ids.extend(receivers.into_values().filter(|rows| rows.len() <= ceiling).flatten());
        self.reopen(|r, _| r.row_id.is_some_and(|id| ids.contains(&id)))
    }
}

impl ReferenceWrites for MemoryGraph {
    fn park_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize> {
        self.commit(|rows| {
            let mut count = 0;
            for key in keys {
                for row in &mut rows.references {
                    if &ReferenceKey::from(&row.value) == key {
                        row.parked = Some(reference_name_tail(&key.reference_name, Some(key.reference_kind.as_str())));
                        count += 1;
                        rows.content = rows.revision;
                    }
                }
            }
            count
        })
    }

    fn delete_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize> {
        self.commit(|rows| {
            let before = rows.references.len();
            rows.references.retain(|r| !keys.contains(&ReferenceKey::from(&r.value)));
            if before != rows.references.len() {
                rows.content = rows.revision;
            }
            before - rows.references.len()
        })
    }

    fn requeue_parked_references(&self, names: Option<&[&str]>) -> Result<usize> {
        self.commit(|rows| rows.reopen(|_, tail| names.is_none_or(|names| names.contains(&tail))))
    }

    fn requeue_parked_references_by_language(
        &self,
        language: Language,
        segments: Option<&[&str]>,
    ) -> Result<(usize, BTreeSet<String>)> {
        self.commit(|rows| {
            let mut files = BTreeSet::new();
            let count = rows.reopen(|r, _| {
                let keep = r.language == Some(language)
                    && segments.is_none_or(|parts| r.reference_name.split('.').any(|s| parts.contains(&s)));
                if keep {
                    files.extend(r.file_path.clone());
                }
                keep
            });
            (count, files)
        })
    }

    fn requeue_retryable_parked_references(&self, names: &[&str], ceiling: usize, modules: usize) -> Result<usize> {
        self.commit(|rows| rows.retry(names, ceiling, modules))
    }

    fn replace_edges_by_key_with_references(&self, keys: &[EdgeKey], refs: &[UnresolvedReference]) -> Result<usize> {
        self.commit(|rows| {
            let removed = rows.delete_edges(keys);
            rows.insert_references(refs);
            removed
        })
    }
}
