//! Encode requests, replies and unsolicited updates exchanged with the builder.

mod build;
mod builder_request;
mod maintenance;
mod messages;
mod outcomes;
mod progress;
mod requests;
mod sync;
pub use build::{BuildAnswer, InitAnswer};
pub use builder_request::BuilderRequest;
pub use maintenance::{MaintenanceReport, MaintenanceStep, StepOutcome};
pub use messages::{BuilderFreshness, BuilderPush, BuilderReply, BuilderToServer};
pub use outcomes::{CatchUpOutcome, EnsureOutcome, SeedOutcome, UnbuiltDirectory, REBUILD_IN_PROGRESS_MESSAGE};
pub use progress::BuildProgress;
pub use sync::{PathsSync, RefusalReason, RefusedPath, SyncAnswer};
