//! Ranking inputs observed before rendering, without changing the ranking.
use serde::Serialize;
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExploreCandidateMeta {
    pub rank: usize,
    pub score: f64,
    pub graph_score: f64,
    pub term_hits: usize,
    pub nodes: usize,
    pub pinned: bool,
    pub named: bool,
    pub central: bool,
    pub entry: bool,
    pub spine: bool,
    pub low_value: bool,
    pub generated: bool,
    pub ambient_declaration: bool,
    pub penalty: f64,
    pub kinds: String,
}
