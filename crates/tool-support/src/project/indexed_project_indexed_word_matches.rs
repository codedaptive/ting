use super::IndexedProject;
use ::shared::Node;
use ::shared::NodeKind;
use ::search::search::rank::node_fts_columns;
use ::search::search::rank::phrase_column_instances;
use ::fts_tokens::fts_tokens;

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
            let mut slot = self.search()?;
            let Some(reader) = slot.as_mut() else {
                return Ok(None);
            };
            let Ok(matches) = reader.phrase_matches(&tokens, true) else {
                return Ok(None);
            };
            matches.ids
        };
        offered.extend(self.layer_view_in(self.graph.store())?.ids.iter().cloned());
        let ordered = {
            let catalog = self.catalog()?;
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
