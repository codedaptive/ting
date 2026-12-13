use shared::EdgeKind;
use shared::Language;
use shared::Node;
use shared::NodeKind;
use store_kit::LayerId;

/// The sizes of the index (the counts of the fork's `getStats` and `getUnresolvedReferencesCount`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GraphCounts {
    /// Nodes.
    pub nodes: usize,
    /// Edges.
    pub edges: usize,
    /// File records.
    pub files: usize,
    /// Unresolved references still pending (not parked as failed).
    pub pending_references: usize,
}

impl Default for NameSubstringOptions {
    fn default() -> Self {
        Self { kinds: Vec::new(), languages: Vec::new(), limit: 30, exclude_prefix: false }
    }
}

/// Store-owned ranking/filtering result consumed directly by explore, without tools-side re-ranking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DominantFileResult {
    pub file_path: String,
    pub edge_count: usize,
    /// 0 when there is no second useful file; otherwise its full count, including one below the 20-edge floor.
    pub next_edge_count: usize,
}

/// A name-substring hit. The LIKE read returns every score as 1.0, without tools-side ranking.
#[derive(Clone, Debug, PartialEq)]
pub struct NameSubstringMatch {
    pub node: Node,
    pub score: f64,
}

/// Empty filter lists do not constrain the scan; kinds are ORed, languages are ORed, and both families are ANDed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameSubstringOptions {
    pub kinds: Vec<NodeKind>,
    pub languages: Vec<Language>,
    /// SQLite LIMIT: 0 returns nothing, any negative value means no limit. Defaults to 30.
    pub limit: i64,
    /// Also require `name NOT LIKE substring + '%'`; wildcard semantics are retained here too.
    pub exclude_prefix: bool,
}

/// What an index's own metadata shows about its last job (server spec rule 56), read per store by `Store::completion`
/// and `Store::own_completion`; a stack's folded answer by `LayeredStore::completion`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexCompletion {
    /// No incomplete mark and a write count recorded: its last job finished.
    Complete,
    /// The incomplete mark is set: a job started and has not finished, because it is still running or was cut short.
    Incomplete,
    /// Neither a write count nor a mark: no finished job is recorded on this index and none is marked as started; either
    /// never indexed or made before rule 56. Nothing shows whether its last job finished, so it is not complete, and an
    /// answer from it gives `incomplete-index`.
    Unrecorded,
}

/// What one layer of the index showed about its state when an answer was read from it (server spec rules 52 to 54).
/// `StateRead` carries one per layer, so an answer can say which state of which layer it was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerState {
    /// The layer: its database file.
    pub layer: LayerId,
    /// The version-control revision the layer records under `INDEXED_AT_COMMIT_KEY`, as stored; `None` when none was
    /// ever recorded. The index writes it empty while a full write is in flight.
    pub recorded_revision: Option<String>,
    /// The layer's write count (`Store::write_count`).
    pub writes: u64,
    /// Whether the layer's last job finished (`Store::completion`).
    pub completion: IndexCompletion,
}

/// The outcome of `Store::read_one_state` and `LayeredStore::read_one_state` (server spec rule 54). In both arms
/// `states` holds one `LayerState` per layer, top layer first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateRead<T> {
    /// The read's value, read wholly within `states`: on no layer did a write transaction commit, or a state key
    /// `LayerState` reads change, while it read.
    Read { value: T, states: Vec<LayerState> },
    /// Every one of `STATE_READ_TRIES` tries saw the stamps move while it read, so no value is returned: never rows
    /// of two states. `states` are the last ones seen; the caller answers `cut-short`, naming `STATE_READ_TRIES`,
    /// and also `incomplete-index` when a layer in `states` is incomplete (rules 46 and 56).
    Unsettled { states: Vec<LayerState> },
}

/// How many times `read_one_state` reads before it answers `StateRead::Unsettled`. Small because each retry is a
/// whole re-read, and a writer that commits faster than three reads is most likely mid-job, so the answer would most
/// likely be incomplete anyway.
pub const STATE_READ_TRIES: usize = 3;

/// The edges table's unique key `(source, target, kind, line, col)`: the identity an edge keeps across layers, where
/// a row id names a row in one database only. On the overlay write handle a layered edge id names an edge, and the
/// handle turns it into its key. An absent `line` or `col` matches the row stored with `ABSENT_COORDINATE`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EdgeKey {
    pub source: String,
    pub target: String,
    pub kind: EdgeKind,
    pub line: Option<u32>,
    pub col: Option<u32>,
}
