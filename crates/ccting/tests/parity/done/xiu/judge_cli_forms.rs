//! Done 11's CLI rows: each spec tool answers as a `ccting <name> ... --json` command (SPEC-ting-xiu.md:5).
use serde_json::Value;

use super::{judged, XiuAnswers, XiuOwner, XiuVerdict, SPEC_TOOLS};

/// `<ID>-cli` for each of the ten spec tools: PASS when `cli.<spec name>.exit` is 0 and `cli/<spec name>.out`
/// parses as a JSON object. Either way the answer is `exit <code>: <first stdout line>; stderr: <first stderr
/// line>` (an absent stream reads as empty), so a refused command shows what it said.
pub fn judge_cli_forms(answers: &XiuAnswers) -> Vec<XiuVerdict> {
    SPEC_TOOLS
        .iter()
        .map(|tool| {
            let result = cli_form(answers, tool.spec_name);
            judged(&format!("{}-cli", tool.row), ":5", XiuOwner::Cli, result)
        })
        .collect()
}

fn cli_form(answers: &XiuAnswers, name: &str) -> Result<String, String> {
    let key = format!("cli.{name}.exit");
    let exit = answers.facts.get(&key).ok_or_else(|| format!("no fact {key}"))?;
    let out = answers.cli.get(name).map(String::as_str).unwrap_or("");
    let first_line = |text: Option<&String>| text.and_then(|text| text.lines().next()).unwrap_or("").to_string();
    let answer = format!(
        "exit {exit}: {}; stderr: {}",
        first_line(answers.cli.get(name)),
        first_line(answers.cli_err.get(name))
    );
    match serde_json::from_str::<Value>(out) {
        Ok(value) if exit == "0" && value.is_object() => Ok(answer),
        _ => Err(answer),
    }
}
