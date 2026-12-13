//! Start and stop the builder and dispatch requests from its JSON line stream.

mod builder_service_stop;
mod handle_request;
mod inspection;
mod requests;
mod service;
#[cfg(feature = "test-support")]
mod teardown;
pub use service::BuilderService;
#[cfg(feature = "test-support")]
pub use teardown::take_stop_graces;
