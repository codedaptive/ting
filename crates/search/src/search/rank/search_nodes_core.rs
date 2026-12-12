use super::{search_nodes_on_catalog, NodeCatalog, SearchLimit, SearchOptions, SearchResult};
use crate::search::corpus::SearchReader;
use ::store::Store;

pub fn search_nodes_core(
    store: &Store,
    catalog: &mut NodeCatalog,
    reader: &mut Option<SearchReader>,
    query: &str,
    options: &SearchOptions,
    limit: SearchLimit,
) -> Result<Vec<SearchResult>, String> {
    catalog.refresh(store)?;
    search_nodes_on_catalog(store, catalog, reader, query, options, limit)
}
