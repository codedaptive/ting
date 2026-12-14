//! In-memory query inputs shared by the integration tests.
mod fake_orphans_io;
mod fake_orphans_store;
pub use fake_orphans_io::FakeIo;
pub use fake_orphans_store::{node, edge, unresolved_base, FakeStore};
