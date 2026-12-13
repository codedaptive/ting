use crate::{MemoryGraph, Result, Rows};
use graph_api::{BatchReport, EdgeKey, EdgeWrites, FileWrites, ReplaceReport, StoreBatch};
use std::collections::HashSet;

impl Rows {
    fn delete(&mut self, path: &str) -> usize {
        self.files.remove(path);
        let mut ids = HashSet::new();
        self.nodes.retain(|(_, n)| {
            if n.file_path != path {
                return true;
            }
            ids.insert(n.id.clone());
            false
        });
        self.edges.retain(|(_, e)| !ids.contains(&e.source) && !ids.contains(&e.target));
        self.pending.retain(|from| !ids.contains(from));
        ids.len()
    }

    fn write(&mut self, batch: &StoreBatch) -> BatchReport {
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
        self.pending.extend(batch.references.iter().map(|r| r.from_node_id.clone()));
        report.references = batch.references.len();
        for f in batch.files {
            let mut file = f.clone();
            file.size = file.size.min(i64::MAX as u64);
            file.generated = Some(file.generated.unwrap_or(false));
            self.files.insert(file.path.clone(), file);
            report.files += 1;
        }
        report
    }
}

impl FileWrites for MemoryGraph {
    fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport> {
        Ok(self.0.borrow_mut().write(batch))
    }

    fn replace_file_rows(&self, paths: &[&str], batch: &StoreBatch) -> Result<ReplaceReport> {
        let mut rows = self.0.borrow_mut();
        let deleted_nodes = paths.iter().map(|p| rows.delete(p)).sum();
        Ok(ReplaceReport { deleted_nodes, written: rows.write(batch) })
    }

    fn delete_file_rows(&self, path: &str) -> Result<usize> {
        Ok(self.0.borrow_mut().delete(path))
    }
}

impl EdgeWrites for MemoryGraph {
    fn delete_edges_by_key(&self, keys: &[EdgeKey]) -> Result<usize> {
        let mut rows = self.0.borrow_mut();
        let before = rows.edges.len();
        rows.edges.retain(|(_, e)| !keys.contains(&EdgeKey::from(e)));
        Ok(before - rows.edges.len())
    }

    fn max_edge_id(&self) -> Result<i64> {
        Ok(self.0.borrow().edges.last().map_or(0, |(id, _)| *id))
    }
}
