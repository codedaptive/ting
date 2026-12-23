use super::updating_guidance::updating_guidance;
use crate::engine::Engine;
use ::server_core::protocol::CliCommandAnswer;
use std::path::Path;

pub(super) fn updating_answer(
    engine: &Engine,
    root: &Path,
    folder: Option<&str>,
    judged: bool,
    json: bool,
) -> Result<CliCommandAnswer, String> {
    let result = updating_guidance(engine, root, folder, judged, json)?;
    let mut stdout: String = result.content.into_iter().map(|item| item.text).collect();
    stdout.push('\n');
    Ok(CliCommandAnswer { stdout, exit_code: 0, kind: result.kind, ..Default::default() })
}
