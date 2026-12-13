//! Compare folder revisions and file contents and catch up a stale file.

pub mod bytes_hash;
pub mod catch_up;
pub mod folder_moved_files;
pub mod folder_revision_moved;
pub mod is_stale;
pub mod moved_files;
pub mod revision_move;
pub mod revision_moved;

pub use bytes_hash::bytes_hash;
pub use catch_up::catch_up;
pub use folder_moved_files::folder_moved_files;
pub use folder_revision_moved::folder_revision_moved;
pub use is_stale::is_stale;
pub use moved_files::moved_files;
pub use revision_move::RevisionMove;
pub use revision_moved::revision_moved;
