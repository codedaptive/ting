use super::context_memo::ContextMemo;
use crate::lru_memo::LruMemo;
use super::MemoBounds;

impl ContextMemo {
    pub(super) fn new(bounds: &MemoBounds) -> Self {
        ContextMemo {
            nodes_by_name: LruMemo::new(bounds.nodes_by_name),
            nodes_by_lower_name: LruMemo::new(bounds.nodes_by_name),
            nodes_in_file: LruMemo::new(bounds.nodes_in_file),
            nodes_by_qualified_name: LruMemo::new(bounds.nodes_by_qualified_name),
            node_by_id: LruMemo::new(bounds.node_by_id),
            file_text: LruMemo::new(bounds.file_text),
            file_lines: LruMemo::new(bounds.file_text),
            file_exists: LruMemo::new(bounds.disk_probes),
            is_directory: LruMemo::new(bounds.disk_probes),
            list_directories: LruMemo::new(bounds.disk_probes),
            supertype_nodes: LruMemo::new(bounds.supertypes),
            supertype_names: LruMemo::new(bounds.supertypes),
            keep_files: bounds.all_files,
            files: None,
            file_stems: None,
            keep_names: bounds.nodes_by_name > 0,
            name_misses: 0,
            names: None,
        }
    }
}
