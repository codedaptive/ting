//! The engine: what every session of one server shares, its tools, its open projects and its index builder.

mod engine;
pub use engine::Engine;
#[cfg(feature = "test-support")]
pub mod shutdown_settles_measurement;
