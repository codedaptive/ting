//! Fit whole sections to the answer and record only delivered source.

mod assemble_explore_text;
mod build_explore_epilogue;
mod collect_explore_emission;
mod explore_epilogue_reserve;
mod explore_fallback_notes;
mod explore_pointer_line;
mod explore_summary;
mod explore_trimmed_files;
mod finish_explore;

use assemble_explore_text::assemble_explore_text;
pub use explore_epilogue_reserve::explore_epilogue_reserve;
pub use finish_explore::finish_explore;
