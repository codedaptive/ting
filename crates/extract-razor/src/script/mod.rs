//! Helpers porting the fork's `src/extraction/razor-script.ts`.

mod blank_control;
mod blank_razor;
mod blanking;
mod closing_text;
mod is_javascript_block;
mod keep_emitted_script;
mod past_bracket;
mod past_expression;
mod skip_csharp_string;
pub(crate) use blanking::blank_razor_comments;
pub(crate) use blanking::blank_razor_in_script;
pub(crate) use is_javascript_block::is_javascript_block;
