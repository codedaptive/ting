use super::search_options::SearchOptions;
use super::ViewTotals;

impl Default for SearchOptions {
    fn default() -> SearchOptions {
        SearchOptions {
            kinds: Vec::new(),
            unknown_kind: false,
            languages: Vec::new(),
            limit: 100,
            offset: 0,
            project_name_tokens: None,
            deprioritized: None,
            layer_node_ids: None,
            view_totals: ViewTotals::Store,
        }
    }
}
