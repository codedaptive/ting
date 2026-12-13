//! Test-only: rows written with the kernel's own writer (`::kernel::buffers`), so every decode test reads exactly the
//! bytes the kernel's walkers emit.

use ::kernel::buffers::build_meta;
use ::kernel::buffers::Arena;
use ::kernel::buffers::BoolFlags;
use ::kernel::buffers::EdgeRow;
use ::kernel::buffers::EmitOut;
use ::kernel::buffers::NodeRow;
use ::kernel::buffers::RefRow;
use ::kernel::buffers::Tables;
use ::kernel::buffers::NONE;
use ::kernel::buffers::NONE_STR;

/// A kernel table builder: an arena and the three row tables.
#[derive(Default)]
pub(crate) struct TestTables {
    pub arena: Arena,
    pub tables: Tables,
}

impl TestTables {
    /// A node row with the required strings set and every optional field absent.
    pub fn plain_node(&mut self, kind: u8, name: &str, id: &str) -> NodeRow {
        let name_ref = self.arena.put(name);
        let qn_ref = self.arena.put(&format!("q::{name}"));
        let id_ref = self.arena.put(id);
        NodeRow {
            kind,
            visibility: 0,
            flags: BoolFlags::default(),
            start_line: 1,
            end_line: 2,
            start_column: 0,
            end_column: 1,
            name: name_ref,
            qualified_name: qn_ref,
            id: id_ref,
            docstring: NONE_STR,
            signature: NONE_STR,
            decorators: NONE_STR,
            type_parameters: NONE_STR,
            return_type: NONE_STR,
            extra_json: NONE_STR,
        }
    }

    /// An edge row between two node rows, every optional field absent.
    pub fn plain_edge(&self, source_idx: u32, target_idx: u32, kind: u8) -> EdgeRow {
        EdgeRow {
            source_idx,
            target_idx,
            kind,
            provenance: 0,
            line: NONE,
            column: NONE,
            metadata_json: NONE_STR,
            source_id_str: NONE_STR,
            target_id_str: NONE_STR,
        }
    }

    /// A ref row from a node row, no candidates.
    pub fn plain_ref(&mut self, from_idx: u32, kind: u8, name: &str) -> RefRow {
        let name_ref = self.arena.put(name);
        RefRow {
            from_idx,
            kind,
            line: 3,
            column: 4,
            reference_name: name_ref,
            candidates: NONE_STR,
            from_id_str: NONE_STR,
        }
    }

    /// The five tables, with no errors JSON.
    pub fn finish(self) -> EmitOut {
        self.finish_with_errors(None)
    }

    /// The five tables, with the given errors JSON in the arena.
    pub fn finish_with_errors(mut self, errors_json: Option<&str>) -> EmitOut {
        let errors = errors_json.map(|e| self.arena.put(e)).unwrap_or(NONE_STR);
        let meta = build_meta(&self.tables, self.arena.len(), errors, 1.5);
        EmitOut {
            meta,
            nodes: self.tables.nodes,
            edges: self.tables.edges,
            refs: self.tables.refs,
            arena: self.arena.into_vec(),
        }
    }
}
