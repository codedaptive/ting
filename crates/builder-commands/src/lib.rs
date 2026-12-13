//! Handle explicit index operations and sync requests for a root and folder.

mod await_explicit_build;
mod catch_up_layer;
mod claim;
mod guard_paths;
mod index_root;
mod init_root;
mod init_wait;
mod register_root;
mod remove_index_root;
mod sync;
pub use catch_up_layer::catch_up_layer;
pub use index_root::index_root;
pub use init_root::init_root;
pub use register_root::register_root;
pub use remove_index_root::remove_index_root;
pub use sync::{sync_paths_root, sync_root};
