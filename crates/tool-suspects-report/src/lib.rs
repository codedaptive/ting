//! Report suspect targets and the calls that led to them.

mod format_suspects;
mod suspects_json_text;
mod suspects_to_json;
pub use format_suspects::format_suspects;
pub use suspects_json_text::suspects_json_text;
pub use suspects_to_json::suspects_to_json;
use tool_suspects_rank::{Suspect, SuspectEdge, SuspectFlag};
use tool_support::queries_shared::confidence_json;
