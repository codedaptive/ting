use crate::{MemoryGraph, Result, Rows};
use graph_data::{BatchReport, EdgeKey, ReplaceReport, StoreBatch};
use graph_api::{EdgeWrites, FileWrites};
use std::collections::HashSet;

impl Rows {
    fn delete(&mut self, path: &str) -> usize {
        let file = self.files.remove(path);
        self.inputs.remove(path);
        let mut ids = HashSet::new();
        self.nodes.retain(|(_, n)| {
            if n.file_path != path {
                return true;
            }
            ids.insert(n.id.clone());
            false
        });
        self.edges.retain(|(_, e)| !ids.contains(&e.source) && !ids.contains(&e.target));
        self.references.retain(|r| !ids.contains(&r.value.from_node_id));
        if file.is_some() || !ids.is_empty() {
            self.content = self.revision;
        }
        ids.len()
    }

    pub(super) fn delete_edges(&mut self, keys: &[EdgeKey]) -> usize {
        let before = self.edges.len();
        self.edges.retain(|(_, e)| !keys.contains(&EdgeKey::from(e)));
        if before != self.edges.len() {
            self.content = self.revision;
        }
        before - self.edges.len()
    }

    pub(super) fn write(&mut self, batch: &StoreBatch) -> BatchReport {
        let mut report = BatchReport::default();
        for (i, n) in batch.nodes.iter().enumerate() {
            if n.id.is_empty()
                || n.name.is_empty()
                || n.file_path.is_empty()
                || batch.nodes[i + 1..].iter().any(|later| later.id == n.id)
            {
                report.nodes_skipped += 1;
                continue;
            }
            let mut row = n.clone();
            for flag in [&mut row.is_exported, &mut row.is_async, &mut row.is_static, &mut row.is_abstract] {
                flag.get_or_insert(false);
            }
            if let Some((_, old)) = self.nodes.iter_mut().find(|(_, old)| old.id == n.id) {
                *old = row;
            } else {
                self.nodes.push((self.nodes.last().map_or(1, |(id, _)| id + 1), row));
            }
            report.nodes += 1;
        }
        let mut keys: HashSet<_> = self.edges.iter().map(|(_, e)| EdgeKey::from(e)).collect();
        for e in batch.edges {
            if keys.insert(EdgeKey::from(e)) {
                self.edges.push((self.edges.last().map_or(1, |(id, _)| id + 1), e.clone()));
                report.edges += 1;
            } else {
                report.duplicate_edges += 1;
            }
        }
        if report.nodes + report.edges > 0 {
            self.content = self.revision;
        }
        self.insert_references(batch.references);
        report.references = batch.references.len();
        for f in batch.files {
            let mut file = f.clone();
            file.size = file.size.min(i64::MAX as u64);
            file.generated = Some(file.generated.unwrap_or(false));
            let mut previous = self.files.insert(file.path.clone(), file.clone());
            if let Some(old) = &mut previous {
                old.size = file.size;
                old.modified_at = file.modified_at;
            }
            if previous.as_ref() != Some(&file) {
                self.content = self.revision;
            }
            report.files += 1;
        }
        report
    }
}

impl FileWrites for MemoryGraph {
    fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport> {
        self.commit(|rows| rows.write(batch))
    }

    fn replace_file_rows(&self, paths: &[&str], batch: &StoreBatch) -> Result<ReplaceReport> {
        self.commit(|rows| {
            let deleted_nodes = paths.iter().map(|p| rows.delete(p)).sum();
            ReplaceReport { deleted_nodes, written: rows.write(batch) }
        })
    }

    fn delete_file_rows(&self, path: &str) -> Result<usize> {
        self.commit(|rows| rows.delete(path))
    }
}

impl EdgeWrites for MemoryGraph {
    fn delete_edges_by_key(&self, keys: &[EdgeKey]) -> Result<usize> {
        self.commit(|rows| rows.delete_edges(keys))
    }

    fn max_edge_id(&self) -> Result<i64> {
        Ok(self.rows().edges.last().map_or(0, |(id, _)| *id))
    }
}
