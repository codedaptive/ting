//! Check words and missing names against indexed definitions.
use search_corpus_api::CorpusRead;
use tool_protocol::ProjectHandle;
use crate::IndexedProject;
use fts_tokens::fts_tokens;
use search_text::js_length;
use search_bm25::{node_fts_columns, phrase_column_instances};
use shared_model::{Node, NodeKind};
use std::sync::PoisonError;

impl IndexedProject {
    pub(crate) fn indexed_word_matches(
        &self,
        text: &str,
        name_only: bool,
        limit: usize,
    ) -> Result<Option<Vec<Node>>, String> {
        let phrase = fts_tokens(text);
        if phrase.is_empty() || limit == 0 {
            return Ok(Some(Vec::new()));
        }
        let tokens = phrase.iter().map(|t| t.text.clone()).collect::<Vec<_>>();
        let mut offered = {
            let mut slot = self.sidecar()?;
            let Some(reader) = slot.as_mut() else {
                return Ok(None);
            };
            reader.phrase_matches(&tokens, true)?.ids.into_iter().collect::<Vec<_>>()
        };
        // On an overlay the sidecar is the base's, which never indexed the overlay's own nodes; each offered row is
        // checked against its columns below.
        offered.extend(self.layer_ids()?.iter().cloned());
        let ordered = {
            let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
            catalog.refresh(self.graph.store(), self.graph.store())?;
            catalog.ordered_live_ids(offered)
        };
        let mut found = Vec::new();
        for batch in ordered.chunks(64) {
            let ids = batch.iter().map(String::as_str).collect::<Vec<_>>();
            let nodes = self
                .graph
                .store()
                .nodes_by_ids(&ids)
                .map_err(|e| e.to_string())?
                .into_iter()
                .map(|n| (n.id.clone(), n))
                .collect::<std::collections::HashMap<_, _>>();
            for id in batch {
                let Some(node) = nodes.get(id) else {
                    continue;
                };
                if name_only && matches!(node.kind, NodeKind::File | NodeKind::Import) {
                    continue;
                }
                let columns = node_fts_columns(node);
                let columns = if name_only { &columns[1..2] } else { &columns[1..] };
                if phrase_column_instances(columns, &phrase, true).iter().any(|&n| n > 0) {
                    found.push(node.clone());
                    if found.len() >= limit {
                        return Ok(Some(found));
                    }
                }
            }
        }
        Ok(Some(found))
    }

}

impl search_api::NameRead for IndexedProject {
    fn unseen_explore_names(&self, names: &[String]) -> Result<Vec<String>, String> {
        let mut checked = Vec::new();
        for name in names.iter().filter(|n| !n.is_empty() && js_length(n) <= 128) {
            if !checked.contains(name) {
                checked.push(name.clone());
            }
            if checked.len() >= 16 {
                break;
            }
        }
        let mut unseen = Vec::new();
        for name in checked {
            let member = name.split("::").flat_map(|s| s.split('.')).last().unwrap_or("");
            let phrase = member.replace('"', "");
            if phrase.is_empty() {
                continue;
            }
            let exact = {
                let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
                catalog.refresh(self.graph.store(), self.graph.store())?;
                catalog.has_lower_name(member)
            };
            if exact {
                continue;
            }
            // A missing sidecar is an unavailable proof, not evidence that signatures/docstrings lack the word.
            if self.indexed_word_matches(&phrase, false, 1)?.is_some_and(|matches| matches.is_empty()) {
                unseen.push(name);
            }
        }
        Ok(unseen)
    }
}
