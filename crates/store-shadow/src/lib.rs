//! Track the base rows hidden or replaced by an overlay and check its pin.

mod reference_ids;
use reference_ids::in_place_references;
pub use reference_ids::{belongs_to_base, decode, encode, every_reference_kind, in_place_pairs};
mod cache;
pub use cache::{shadowed_paths, ShadowedReads};
mod stack;
mod visibility;
pub use stack::{stat_paths, Stack};
mod visible_base_edge_keys;
pub use visible_base_edge_keys::{visible_base_edge_keys, visible_base_references};
