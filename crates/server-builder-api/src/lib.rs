//! Requests the server makes of the index builder.

mod project_builder;
pub use project_builder::ProjectBuilder;

#[cfg(feature = "contracts")]
pub mod contracts;

/// The builder has no index or lifecycle guidance for this request.
pub const NO_INDEX: builder_protocol::EnsureOutcome = builder_protocol::EnsureOutcome::NoIndex {
    worktree: None,
    unbuilt: None,
};
