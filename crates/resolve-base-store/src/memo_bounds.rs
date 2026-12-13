//! `MemoBounds`: how many answers each of a `StoreContext`'s memos may hold.



/// The entry limits of a `StoreContext`'s per-run memos, each an LRU (`MemoBounds::default()` is the fork's sizes;
/// `MemoBounds::none()` turns every memo off). Each limit counts answers, not nodes: one name's answer is every
/// node of that name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoBounds {
    /// `get_nodes_by_name` answers, by name, and `get_nodes_by_lower_name` answers, by lowered name. Above 0 it also
    /// keeps the known-names set, so a name no node has is answered without a read by name; 0 turns that off too, so
    /// `MemoBounds::none()` reads on every call.
    pub nodes_by_name: usize,
    /// `get_nodes_in_file` answers, by file.
    pub nodes_in_file: usize,
    /// `get_nodes_by_qualified_name` answers, by qualified name.
    pub nodes_by_qualified_name: usize,
    /// `get_node_by_id` answers, by id; an id with no node is remembered too.
    pub node_by_id: usize,
    /// `read_file` answers (a file's whole text) and `read_lines` answers, by path.
    pub file_text: usize,
    /// Each of `file_exists`, `is_directory` and `list_directories`: answers by path, per method.
    pub disk_probes: usize,
    /// Each of `get_supertype_nodes` and `get_unresolved_supertype_names`: answers by node id, per method.
    pub supertypes: usize,
    /// Whether `get_all_files` reads the store once, and `is_indexed_file` and `indexed_files_by_stem` answer from
    /// that list.
    pub all_files: bool,
}

/// The fork's `DEFAULT_CACHE_LIMIT` (`src/resolution/index.ts`): the per-key caches' size.
const LIMIT: usize = 5_000;

impl Default for MemoBounds {
    /// The fork's `ReferenceResolver` cache sizes: 5,000 per key cache; the file text a fifth of that (at least 64),
    /// being heavier; ids four times that (at least 20,000), since every resolved reference re-reads its target a
    /// few times; the supertype memos 50,000, the size at which the fork clears its own. The fork clears its
    /// existence-probe memo at 200,000 entries (`src/resolution/index.ts`:1046); here it is a key cache like the
    /// others.
    fn default() -> Self {
        MemoBounds {
            nodes_by_name: LIMIT,
            nodes_in_file: LIMIT,
            nodes_by_qualified_name: LIMIT,
            node_by_id: (LIMIT * 4).max(20_000),
            file_text: (LIMIT / 5).max(64),
            disk_probes: LIMIT,
            supertypes: 50_000,
            all_files: true,
        }
    }
}

impl MemoBounds {
    /// Every memo off: each call reads the store or the disk (a profile's baseline).
    pub fn none() -> Self {
        MemoBounds {
            nodes_by_name: 0,
            nodes_in_file: 0,
            nodes_by_qualified_name: 0,
            node_by_id: 0,
            file_text: 0,
            disk_probes: 0,
            supertypes: 0,
            all_files: false,
        }
    }
}
