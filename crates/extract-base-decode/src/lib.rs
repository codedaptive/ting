//! Decoding the kernel's five flat tables (meta, nodes, edges, refs, arena; layout in `kernel/src/buffers.rs`) into
//! the shared data model, field for field as the fork's `decodeExtractBuffers` (`src/extraction/kernel/decode.ts`)
//! does. `extract_file` calls the public decoder.

mod arena_list;
mod arena_str;
mod decode_edge;
mod decode_meta;
mod decode_node;
mod decode_ref;
pub mod decode_tables;
mod endpoint_id;
mod merge_extra_json;
mod read_u32;
mod table_meta;
mod tri_flag;
pub use decode_tables::decode_tables;
