//! The position layer: parse a source in a chosen encoding and read node positions as UTF-8 bytes of that source.

mod parse_encoding;
mod parse_source;
pub use offset_map::OffsetMap;
pub use parse_encoding::ParseEncoding;
pub use parse_source::parse_source;
pub use position_layer::PositionLayer;
pub use walk_source::WalkSource;
mod offset_map;
mod position_layer;
mod walk_source;
