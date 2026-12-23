//! File and markup extraction, including Liquid, MyBatis and single-file components.

mod cobol;
pub mod extract_file;
pub mod extract_file_within;
pub mod extract_language_source;
pub mod extract_language_source_with;
pub mod extract_markup_file;
mod extract_markup_file_with;
mod kernel_message_error;
mod liquid;
mod mybatis;
mod non_kernel_walker_extractor;
pub mod parse_check;
mod rust_macro_calls;
mod sfc;
mod vbnet;
mod walker_fallback;
pub mod xiu_reads;
pub use extract_file::extract_file;
pub use extract_file_within::extract_file_within;
pub use extract_language_source::extract_language_source;
pub use extract_language_source_with::extract_language_source_with;
pub use extract_markup_file::extract_markup_file;
pub use parse_check::{parse_check, parse_check_with, ParseCheckAnswer, ParseError, UnsupportedReason};
pub use xiu_reads::{
    arg_side_effects, imports, inline_facts, ArgSideEffectsAnswer, CallPosition, FunctionPosition, ImportStatement,
    ImportsAnswer, InlineBody, InlineFactsAnswer, InlineParam, InlineReason,
};
#[cfg(test)]
mod extract_file_tests;
#[cfg(test)]
mod extract_file_within_tests;
#[cfg(test)]
mod extract_language_source_tests;
#[cfg(test)]
mod extract_language_source_with_tests;
#[cfg(test)]
mod extract_markup_file_tests;
#[cfg(test)]
mod extract_markup_file_with_tests;
#[cfg(test)]
mod kernel_message_error_tests;
#[cfg(test)]
mod non_kernel_walker_extractor_tests;
#[cfg(test)]
mod walker_fallback_tests;
#[cfg(test)]
mod walker_fallback_ts_tests;
#[cfg(test)]
mod walker_fallback_js_tests;
#[cfg(test)]
mod walker_fallback_kotlin_tests;
#[cfg(test)]
mod walker_fallback_dart_tests;
#[cfg(test)]
mod walker_fallback_python_tests;
#[cfg(test)]
mod walker_fallback_lua_tests;
#[cfg(test)]
mod walker_fallback_luau_tests;
#[cfg(test)]
mod walker_fallback_csharp_tests;
