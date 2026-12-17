//! Apply the query limit, filters and project ranking settings.
use tool_protocol::ProjectHandle;
use search_api::SearchResult;
use crate::IndexedProject;
use search_rank::{search_nodes_core, SearchLimit, SearchOptions};
use shared_model::NodeKind;
use std::sync::PoisonError;

use search_api::{SearchRead, RankingPaths};

impl SearchRead for IndexedProject {
    /// The fork's `cg.searchNodes(query, { limit, kinds })` over this project. Delegates to `search_nodes_limited`
    /// with a count limit; it calls `rank::search_nodes_core` on the store, catalog and available sidecar, using the
    /// project's search options, supplied kinds and per-call `deprioritize` predicate. Empty `kinds` adds no kind
    /// restriction, though the query can supply one. If the sidecar cannot be opened or read, search continues without
    /// it. Returns `Err` if the catalog refresh, the layer ids read (on an overlay) or the final hit read fails.
    fn search_nodes(
        &self,
        query: &str,
        kinds: &[NodeKind],
        limit: usize,
    ) -> Result<Vec<SearchResult>, String> {
        self.search_nodes_limited(query, kinds, false, SearchLimit::Count(limit))
    }

    /// Search with `limit` as the number the fork's `searchNodes` receives; the caller performs the CLI's
    /// `parseInt` and `+ 1`. The project's `options.limit` is not read.
    /// Without field filters, a SQLite-rejected filter-only limit (`limit * 5`) or gate-passed LIKE limit (`limit`)
    /// returns exactly `"datatype mismatch"`. A SQLite-rejected FTS limit skips FTS without dropping the reader;
    /// unreadable sidecars fall back to LIKE/fuzzy, and catalog, layer-id (on an overlay) or final-hit read failures return `Err`.
    fn search_nodes_js_limit(
        &self,
        query: &str,
        kinds: &[NodeKind],
        limit: f64,
    ) -> Result<Vec<SearchResult>, String> {
        self.search_nodes_limited(query, kinds, false, SearchLimit::Js(limit))
    }

    /// Search with the CLI's raw `--kind`. The caller performs `parseInt` and `+ 1` (codegraph.ts:1515, :1519),
    /// as for `search_nodes_js_limit`; `Search failed:` is also the caller's prefix (codegraph.ts:1569-1570).
    /// None and an empty string add no kind restriction (`options.kind ? [options.kind as any] : undefined`, :1520).
    /// Known kinds parse case-sensitively as in `parse_query`; kinds union with the text's `kind:` filters
    /// (queries.ts:1965-1968). Kinds are read only as SQL `kind IN (...)` (:2042-2044, :2147-2149, :2216-2218,
    /// :2418-2420, :2504-2506), so an unknown kind answers as a known kind with no rows, including NaN limit errors.
    /// These citations are pinned to the fork at 4fdda779; limit checks occur only on paths that bind a limit.
    /// An impossible `name:` or `path:` filter can return before a limit check.
    fn search_nodes_js_limit_raw_kind(
        &self,
        query: &str,
        kind: Option<&str>,
        limit: f64,
    ) -> Result<Vec<SearchResult>, String> {
        match kind {
            None | Some("") => self.search_nodes_limited(query, &[], false, SearchLimit::Js(limit)),
            Some(kind) => match kind.parse::<NodeKind>() {
                Ok(kind) => self.search_nodes_limited(query, &[kind], false, SearchLimit::Js(limit)),
                Err(_) => self.search_nodes_limited(query, &[], true, SearchLimit::Js(limit)),
            },
        }
    }

    fn has_sidecar(&self) -> bool {
        matches!(self.sidecar().as_deref(), Ok(Some(_)))
    }

    fn project_name_tokens(&self) -> Option<&std::collections::HashSet<String>> {
        self.search_options.project_name_tokens.as_ref()
    }

    fn is_name_segment_vocab_empty(&self) -> Result<bool, String> {
        self.graph.store().is_name_segment_vocab_empty().map_err(|e| e.to_string())
    }
}

impl IndexedProject {
    /// Search with the supplied kinds and limit, the project's settings and catalog, and its sidecar if available.
    /// `unknown_kind` keeps kind filtering on even without supplied kinds, admitting only the query's `kind:` kinds.
    /// Read the project's current `deprioritize` patterns once per call to damp ranking for count, JS-number and raw
    /// kind searches, matching the fork's single searchNodes scoring path (queries.ts:1887-1904).
    /// On an overlay, offer the ids of the nodes the layers hold over the bottom index (`layer_ids`) beside its
    /// sidecar's hits; a store error reading them (a stale overlay) is the search's error. If opening the sidecar
    /// fails, search without it; recover a poisoned catalog lock for the next refresh.
    pub(crate) fn search_nodes_limited(
        &self,
        query: &str,
        kinds: &[NodeKind],
        unknown_kind: bool,
        limit: SearchLimit,
    ) -> Result<Vec<SearchResult>, String> {
        let options = SearchOptions {
            kinds: kinds.to_vec(),
            unknown_kind,
            deprioritized: self.deprioritized_paths(),
            layer_node_ids: self.base.is_some().then(|| self.layer_ids()).transpose()?,
            ..self.search_options.clone()
        };
        let store = self.graph.store();
        match self.sidecar() {
            Ok(mut reader) => {
                let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
                search_nodes_core(store, store, &mut catalog, &mut reader, query, &options, limit)
            }
            Err(_) => {
                let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
                search_nodes_core(store, store, &mut catalog, &mut None::<search_reader::SearchReader>, query, &options, limit)
            }
        }
    }
}
