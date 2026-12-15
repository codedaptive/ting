//! `PhraseMatches`: the nodes holding every token of a phrase.

/// What `SearchReader::phrase_matches` found: the candidates FTS5 would test for the phrase, before the adjacency
/// check (the Kit keeps no positions; ranking checks adjacency on the node's columns) and before scoring.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PhraseMatches {
    /// The live node ids holding a match for every token, each once, sorted.
    pub ids: Vec<String>,
    /// How many of `ids` the base tier answered.
    pub base: usize,
    /// How many of `ids` the delta tier answered.
    pub delta: usize,
}
