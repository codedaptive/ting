//! `SearchOptions`: what a node search is asked for beside its query.

use ::shared_model::Language;
use ::shared_model::NodeKind;
use std::collections::HashSet;
use std::sync::Arc;

/// The fork's `SearchOptions` (types.ts) as `searchNodes` reads it (`kinds`, `languages`, `limit`, `offset`), plus the
/// two project settings the fork's `QueryBuilder` holds and its rescoring reads: the project-name tokens (#720) and
/// the `deprioritize` path predicate (#982); plus, on an overlay, the ids of the nodes in the paths it holds
/// (`layer_node_ids`). `Default` is the fork's: limit 100, offset 0, no kinds or languages (every
/// one), no project-name tokens, nothing deprioritized, no overlay's node ids.
#[derive(Clone)]
pub struct SearchOptions {
    /// Node kinds to keep; empty keeps every kind unless `unknown_kind`. Merged with the query's `kind:` filters (union).
    pub kinds: Vec<NodeKind>,
    /// The caller asked for a kind no `NodeKind` names. The fork passes raw `--kind` strings into SQL `kind IN (...)`
    /// (queries.ts:2147-2149 at 4fdda779). This keeps the kind filter on even when `kinds` is empty, so only the union
    /// of `kinds` and the query's `kind:` kinds passes, or nothing if both are empty.
    pub unknown_kind: bool,
    /// Languages to keep; empty keeps every language. Merged with the query's `lang:` filters (union).
    pub languages: Vec<Language>,
    /// How many results to return.
    pub limit: usize,
    /// How many candidates of the first source that answers to skip (the fork pages each source, not the result).
    pub offset: usize,
    /// The project-name tokens path scoring drops from the query (`derive_project_name_tokens`).
    pub project_name_tokens: Option<HashSet<String>>,
    /// The project's `deprioritize` predicate over file paths; `None` deprioritizes nothing.
    pub deprioritized: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>,
    /// The ids of the nodes in the paths an overlay holds over its base, offered to the full-text match beside the
    /// sidecar's hits (an overlay's search reads its base's sidecar, which never indexed them); `None` on a plain index.
    pub layer_node_ids: Option<Arc<Vec<String>>>,
}

impl Default for SearchOptions {
    /// The fork's defaults (`searchNodes`: `limit = 100, offset = 0`), every kind and language, no unknown kind, project settings or overlay ids.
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
        }
    }
}
