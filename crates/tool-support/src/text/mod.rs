//! Text helpers the tools' answers share: how the fork formats what they print.

pub mod follow_up_name;
pub use follow_up_name::follow_up_name;
#[cfg(test)]
mod follow_up_name_tests;
pub mod megabytes_fixed_two;
pub mod truncate_output;
pub mod number_source_lines;
pub use number_source_lines::number_source_lines;
#[cfg(test)]
mod number_source_lines_tests;
pub use megabytes_fixed_two::megabytes_fixed_two;
pub use truncate_output::truncate_output;
#[cfg(test)]
mod megabytes_fixed_two_tests;
#[cfg(test)]
mod truncate_output_tests;
pub mod trim_js_whitespace;
pub use trim_js_whitespace::trim_js_whitespace;
#[cfg(test)]
mod trim_js_whitespace_tests;
mod comma_count;
pub use comma_count::comma_count;
#[cfg(test)]
mod comma_count_tests;
