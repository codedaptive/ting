use crate::Answered;
use ::server_core::protocol::ToolResult;
use std::io::Write;

pub fn write_tool_answer(answer: ToolResult, out: &mut dyn Write) -> Result<Answered, String> {
    let text: String = answer.content.into_iter().map(|item| item.text).collect();
    writeln!(out, "{text}").map_err(|error| error.to_string())?;
    Ok(Answered { exit_code: 0, kind: answer.kind })
}
