//! `decode_node`: one node row into a `Node` (the node loop of the fork's `decodeExtractBuffers`).

use super::arena_list::arena_list;
use super::arena_str::arena_str;
use super::merge_extra_json::merge_extra_json;
use super::read_u32::read_u32;
use super::tri_flag::tri_flag;
use ::kernel::buffers::FLAG_IS_ABSTRACT;
use ::kernel::buffers::FLAG_IS_ASYNC;
use ::kernel::buffers::FLAG_IS_EXPORTED;
use ::kernel::buffers::FLAG_IS_STATIC;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::Visibility;
use crate::control::KernelError;

// Byte offsets in a node row (`kernel/src/buffers.rs`, the fork's `NODE` in `layout.ts`). The metrics slot (92) is
// reserved and always 0; the fork's decode does not read it.
const KIND: usize = 0;
const VISIBILITY: usize = 1;
const FLAGS: usize = 2;
const START_LINE: usize = 4;
const END_LINE: usize = 8;
const START_COLUMN: usize = 12;
const END_COLUMN: usize = 16;
const NAME: usize = 20;
const QUALIFIED_NAME: usize = 28;
const ID: usize = 36;
const DOCSTRING: usize = 44;
const SIGNATURE: usize = 52;
const DECORATORS: usize = 60;
const TYPE_PARAMETERS: usize = 68;
const RETURN_TYPE: usize = 76;
const EXTRA_JSON: usize = 84;

/// The visibility byte's values (the fork's `VISIBILITIES`); 0 and anything past the table mean absent.
const VISIBILITIES: [Option<Visibility>; 5] = [
    None,
    Some(Visibility::Public),
    Some(Visibility::Private),
    Some(Visibility::Protected),
    Some(Visibility::Internal),
];

/// The node in `row`. `file_path`, `language` and `updated_at` come from the call, as in the fork, where every node
/// of one decode shares one `Date.now()`. A kind past the node-kind table or an absent name, qualified name or id is
/// a decode error (the fork's decode assumes the walker never writes one).
pub(crate) fn decode_node(
    row: &[u8],
    arena: &[u8],
    file_path: &str,
    language: Language,
    updated_at: i64,
) -> Result<Node, KernelError> {
    let required = |at: usize, field: &str| -> Result<String, KernelError> {
        arena_str(arena, row, at)?.ok_or_else(|| KernelError::Decode(format!("node row without its {field}")))
    };
    let kind_byte = row[KIND];
    let kind = *NodeKind::ALL
        .get(kind_byte as usize)
        .ok_or_else(|| KernelError::Decode(format!("node kind {kind_byte} past the node-kind table")))?;
    let flags = u16::from_le_bytes([row[FLAGS], row[FLAGS + 1]]);
    let node = Node {
        id: required(ID, "id")?,
        kind,
        name: required(NAME, "name")?,
        qualified_name: required(QUALIFIED_NAME, "qualified name")?,
        file_path: file_path.to_string(),
        language,
        start_line: read_u32(row, START_LINE),
        end_line: read_u32(row, END_LINE),
        start_column: read_u32(row, START_COLUMN),
        end_column: read_u32(row, END_COLUMN),
        docstring: arena_str(arena, row, DOCSTRING)?,
        signature: arena_str(arena, row, SIGNATURE)?,
        visibility: VISIBILITIES.get(row[VISIBILITY] as usize).copied().flatten(),
        is_exported: tri_flag(flags, FLAG_IS_EXPORTED),
        is_async: tri_flag(flags, FLAG_IS_ASYNC),
        is_static: tri_flag(flags, FLAG_IS_STATIC),
        is_abstract: tri_flag(flags, FLAG_IS_ABSTRACT),
        decorators: arena_list(arena, row, DECORATORS)?,
        type_parameters: arena_list(arena, row, TYPE_PARAMETERS)?,
        return_type: arena_str(arena, row, RETURN_TYPE)?,
        updated_at,
    };
    match arena_str(arena, row, EXTRA_JSON)? {
        Some(extra) => merge_extra_json(node, &extra),
        None => Ok(node),
    }
}
