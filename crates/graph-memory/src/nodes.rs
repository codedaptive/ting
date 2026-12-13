use crate::{MemoryGraph, Result};
use graph_api::{CatalogNode, CatalogReads, NameSubstringMatch, NameSubstringOptions, NodeReads};
use shared_model::{Node, NodeKind};

impl CatalogReads for MemoryGraph {
    fn node_catalog_after(&self, after: i64, limit: usize) -> Result<Vec<CatalogNode>> {
        Ok(self
            .0
            .borrow()
            .nodes
            .iter()
            .filter(|(id, _)| *id > after)
            .take(limit)
            .map(|&(row_id, ref n)| CatalogNode {
                row_id,
                id: n.id.clone(),
                kind: n.kind,
                language: n.language,
                file_path: n.file_path.clone(),
                name: n.name.clone(),
                qualified_name: n.qualified_name.clone(),
            })
            .collect())
    }
}

impl MemoryGraph {
    pub(crate) fn matching(&self, keep: impl Fn(&Node) -> bool) -> Vec<Node> {
        let mut nodes: Vec<_> = self.0.borrow().nodes.iter().filter(|(_, n)| keep(n)).map(|(_, n)| n.clone()).collect();
        nodes.sort_by(|a, b| (&a.file_path, a.start_line, &a.id).cmp(&(&b.file_path, b.start_line, &b.id)));
        nodes
    }
}

impl NodeReads for MemoryGraph {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>> {
        Ok(self.0.borrow().nodes.iter().find(|(_, n)| n.id == id).map(|(_, n)| n.clone()))
    }
    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>> {
        Ok(self.matching(|n| ids.contains(&n.id.as_str())))
    }
    fn nodes_by_file(&self, file_path: &str) -> Result<Vec<Node>> {
        Ok(self.matching(|n| n.file_path == file_path))
    }
    fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>> {
        Ok(self.matching(|n| n.name == name))
    }
    fn nodes_by_qualified_name(&self, name: &str) -> Result<Vec<Node>> {
        Ok(self.matching(|n| n.qualified_name == name))
    }
    fn nodes_by_lower_name(&self, name: &str) -> Result<Vec<Node>> {
        Ok(self.matching(|n| n.name.eq_ignore_ascii_case(name)))
    }
    fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>> {
        Ok(self.matching(|n| n.kind == kind))
    }
    fn nodes_by_name_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<Node>> {
        let upper = format!("{prefix}\u{ffff}");
        let mut nodes = self.matching(|n| n.name.as_str() >= prefix && n.name < upper);
        nodes.sort_by(|a, b| a.name.cmp(&b.name));
        nodes.truncate(limit);
        Ok(nodes)
    }
    fn nodes_by_name_substring(
        &self,
        substring: &str,
        options: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>> {
        let mut hits = vec![];
        for (_, node) in &self.0.borrow().nodes {
            if !options.kinds.is_empty() && !options.kinds.contains(&node.kind)
                || !options.languages.is_empty() && !options.languages.contains(&node.language)
            {
                continue;
            }
            let name = node.name.split('\0').next().unwrap();
            let mut starts = name.char_indices().map(|(i, _)| i).chain([name.len()]);
            if !(options.exclude_prefix && matches_prefix(name, substring))
                && starts.any(|i| matches_prefix(&name[i..], substring))
            {
                hits.push((name.chars().count(), NameSubstringMatch { node: node.clone(), score: 1.0 }));
            }
        }
        hits.sort_by_key(|(length, _)| *length);
        hits.truncate(usize::try_from(options.limit).unwrap_or(usize::MAX));
        Ok(hits.into_iter().map(|(_, hit)| hit).collect())
    }
}

/// Match an ASCII-insensitive LIKE pattern at the start of the remaining text.
/// A percent sign can consume another character if the suffix fails.
fn matches_prefix(mut text: &str, mut pattern: &str) -> bool {
    let mut retry = None;
    while let Some(p) = pattern.chars().next() {
        if p == '%' {
            pattern = &pattern[1..];
            retry = Some((text, pattern));
            continue;
        }
        let Some(c) = text.chars().next() else { return false };
        if p == '_' || p.eq_ignore_ascii_case(&c) {
            pattern = &pattern[p.len_utf8()..];
            text = &text[c.len_utf8()..];
        } else if let Some((saved, suffix)) = retry {
            let Some(first) = saved.chars().next() else { return false };
            text = &saved[first.len_utf8()..];
            pattern = suffix;
            retry = Some((text, pattern));
        } else {
            return false;
        }
    }
    true
}
