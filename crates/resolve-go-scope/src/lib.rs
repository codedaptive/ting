//! Go scope for reference resolution.

mod blank_go_code;
mod go_block_at;
mod go_header_blocks;
mod go_local_decl;
mod go_local_decl_at;
mod go_scope_index;
mod go_scopes;
mod go_scopes_index;
mod go_scopes_of;
mod go_statement_end;
mod read_go_scopes;

pub use blank_go_code::blank_go_code;
pub use go_local_decl::go_local_decl;
pub use go_local_decl_at::go_local_decl_at;
pub use go_scope_index::GoScopeIndex;
pub use go_scopes::GoScopes;
pub use go_statement_end::go_statement_end;
