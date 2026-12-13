//! Supervise the builder child and route its replies and pushes to callers.

mod client;
mod ensure;
mod index;
mod layers;
mod management;
mod options;
mod reader;
mod release;
mod restart;
mod rpc;
mod spawn_builder;
#[cfg(feature = "test-support")]
pub mod stand_in_builder;
mod state;
mod sync;
mod tracking;
pub use client::BuilderClient;
pub use layers::LayerReadiness;
pub use options::{BuilderClientOptions, BuilderClientTimings};

#[cfg(feature = "test-support")]
pub use restart::restart_delays;
