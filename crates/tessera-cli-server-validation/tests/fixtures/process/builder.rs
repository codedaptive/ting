//! Disable builder restarts and close the client's pipes before checking for stragglers.
use server_host_builder::builder::{BuilderOnDemand, ProjectBuilder};
use std::sync::Arc;

pub(crate) struct RunningBuilder(pub Arc<BuilderOnDemand>);

impl Drop for RunningBuilder {
    fn drop(&mut self) { self.0.stop(); }
}
