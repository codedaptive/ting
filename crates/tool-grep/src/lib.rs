//! Grep search, result processing and tool handling.

pub mod grep {
    pub use tool_grep_index::*;
    pub use tool_grep_render as format;
}

pub mod handlers {
    pub use tool_grep_handler as grep;
}
