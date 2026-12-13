//! The tokens-saved estimate of an answer that replaces reading (server spec rules 24-29): the files it credits and
//! their baseline (`count_tokens_saved`), the line or JSON `saved` object it puts on a tool's result
//! (`with_tokens_saved`), the files a read credits, taken only from a settled answer (`settled_files`), the one-state
//! answer that credits a settled answer's shown files (`answer_noting_in_one_state`), the filter that keeps the files
//! its printed text shows (`printed_files`), and the help sentence the tools' descriptions carry
//! (`TOKENS_SAVED_HELP`).

mod answer_noting_in_one_state;
mod count_tokens_saved;
mod printed_files;
mod read_baseline_files;
mod saved_line;
mod saved_object;
mod settled_files;
mod tokens_saved;
mod tokens_saved_help;
mod with_tokens_saved;

pub use answer_noting_in_one_state::answer_noting_in_one_state;
pub use count_tokens_saved::count_tokens_saved;
pub use settled_files::settled_files;
pub use tokens_saved::TokensSaved;
pub use tokens_saved_help::TOKENS_SAVED_HELP;
pub use with_tokens_saved::with_tokens_saved;
