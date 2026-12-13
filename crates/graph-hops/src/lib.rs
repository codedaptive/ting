//! How a synthesized hop reads: the fork's synthesized-hop.ts, the one wording every surface that prints a
//! dynamic-dispatch hop renders.

pub mod describe_synthesized_hop;
mod js_value;
mod synthesized_hop;
pub use describe_synthesized_hop::describe_synthesized_hop;
pub use synthesized_hop::SynthesizedHop;
