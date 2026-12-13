//! Go calls for reference resolution.

mod go_type_position_target;
mod match_go_asserted_call;
mod match_go_chained_call;
mod match_go_indexed_call;

pub use go_type_position_target::go_type_position_target;
pub use match_go_asserted_call::match_go_asserted_call;
pub use match_go_chained_call::match_go_chained_call;
pub use match_go_indexed_call::match_go_indexed_call;
