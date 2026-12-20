use ::cli_support::{write_tool_answer, Answered};
use ::store::{StateRead, StoreError};
use ::tool_support::handlers::{one_state_json_with_folder, one_state_text_with_folder, OneStateAnswer};
use std::io::Write;

pub(crate) fn answer_stale_layer(
    guidance: Option<StateRead<OneStateAnswer>>,
    waiting: usize,
    json: bool,
    error: &StoreError,
    out: &mut dyn Write,
) -> Result<Answered, String> {
    let guidance = guidance.ok_or_else(|| error.to_string())?;
    let answer = if json {
        one_state_json_with_folder(guidance, &[], None, waiting)
    } else {
        one_state_text_with_folder(guidance, &[], None, waiting)
    };
    write_tool_answer(answer, out)
}
