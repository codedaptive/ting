//! Text helpers the tools' answers share: how the fork formats what they print.

pub mod follow_up_name;
pub mod megabytes_fixed_two;
pub mod number_source_lines;
pub mod trim_js_whitespace;
pub mod truncate_output;

pub use follow_up_name::follow_up_name;
pub use megabytes_fixed_two::megabytes_fixed_two;
pub use number_source_lines::number_source_lines;
pub use trim_js_whitespace::trim_js_whitespace;
pub use truncate_output::truncate_output;
