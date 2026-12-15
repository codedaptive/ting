//! `NodeCatalog::segment_candidate_names`: the vocabulary names a miss diagnostic proposes (queries.ts:2250-2300).

use ::shared_model::NodeKind;

use super::NodeCatalog;

impl NodeCatalog {
    /// The names of every vocabulary segment equal to one of `words`, in segment order and each segment's name order,
    /// duplicates kept, keeping only names a node other than a file or an import carries (queries.ts:2297-2298), and
    /// then at most `limit` of them.
    pub fn segment_candidate_names(&self, words: &[String], limit: usize) -> Vec<String> {
        self.segment_vocab
            .iter()
            .filter(|(segment, _)| words.contains(segment))
            .flat_map(|(_, names)| names.iter())
            .filter(|name| self.has_live_node(name))
            .take(limit)
            .cloned()
            .collect()
    }

    fn has_live_node(&self, name: &str) -> bool {
        self.by_name
            .get(name)
            .into_iter()
            .flatten()
            .any(|&at| !matches!(self.rows[at].kind, NodeKind::File | NodeKind::Import))
    }
}
