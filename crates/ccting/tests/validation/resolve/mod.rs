//! Resolve's validation tests, both ignored and run by hand: `frameworks_detection`, the parity-pin
//! detector harness step, and `three_min_js_census`, the interface-impl edge census over three.min.js.
//! `synth_index` is tests/resolve's store-keeping index, included by path for the census.

mod frameworks_detection;
#[allow(dead_code)]
#[path = "../../resolve/support/synth_index.rs"]
mod synth_index;
mod three_min_js_census;
