//! The requests, replies and guidance the server and its clients exchange.

pub mod building_note;
mod error_code;
pub mod error_reply;
mod protocol_version;
pub mod result_reply;
pub mod server_info;
pub mod unbuilt_directory_note;
pub mod unseeded_worktree_note;
pub use error_code::error_reply_named;
pub use error_code::ErrorCode;
pub use error_reply::error_reply;
pub use protocol_version::NOT_INITIALIZED;
pub use protocol_version::PROTOCOL_VERSION;
pub use result_reply::result_reply;
pub use server_info::server_info;
