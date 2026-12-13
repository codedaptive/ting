//! Context assembly after retrieval: graph expansion, bounded code blocks and formatting.

mod build_call_paths_section;
mod build_context_options;
mod build_context_options_default;
mod build_low_confidence_note;
mod build_task_context;
mod code_block;
mod context_stats;
mod format_bytes;
mod format_context_as_json;
mod format_context_as_markdown;
mod low_confidence_marker;
mod task_context;

pub use build_call_paths_section::build_call_paths_section;
pub use build_context_options::BuildContextOptions;
pub use build_low_confidence_note::build_low_confidence_note;
pub use build_task_context::build_task_context;
pub use code_block::CodeBlock;
pub use context_stats::ContextStats;
pub use format_bytes::format_bytes;
pub use format_context_as_json::format_context_as_json;
pub use format_context_as_markdown::format_context_as_markdown;
pub use low_confidence_marker::LOW_CONFIDENCE_MARKER;
pub use task_context::TaskContext;
