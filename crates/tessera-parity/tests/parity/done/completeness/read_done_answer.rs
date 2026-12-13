//! A forms.tsv row and its raw answer, read into one DoneAnswer.
use super::DoneAnswer;

/// The neutral tools whose `-j` rows tool/tessera_args.mjs sends to Tessera's CLI (its `jsonCli`), of the four this
/// check asks; every other `query` row but affected's goes to the MCP tool.
const JSON_CLI_TOOLS: [&str; 2] = ["callers", "impact"];

/// The answer `text` (lib.sh's capture: stdout, then `--- stderr ---` and the stderr when there is any, then
/// `--- exit <code> ---`) of the forms.tsv `row` (`<route>\t<tool>/<id>\t<arg>...`). The route says the surface: `cli`
/// is the CLI, `call` the MCP tool, and `query` is routed as tool/tessera_args.mjs routes a queries.tsv row: affected and the
/// `-j` rows of callers and impact to the CLI, the rest to the MCP tool. Quiet when the arguments hold `-q` or
/// `--quiet`. Err names a row that is not of that shape.
pub fn read_done_answer(row: &str, text: &str) -> Result<DoneAnswer, String> {
    let fields: Vec<&str> = row.split('\t').collect();
    let [route, id, args @ ..] = fields.as_slice() else {
        return Err(format!("forms.tsv row has no answer id: {row}"));
    };
    let Some((tool, _)) = id.split_once('/') else {
        return Err(format!("answer id is not <tool>/<id>: {id}"));
    };
    let cli = match *route {
        "cli" => true,
        "call" => false,
        "query" => tool == "affected" || (JSON_CLI_TOOLS.contains(&tool) && args.contains(&"-j")),
        other => return Err(format!("{id}: unknown route {other}")),
    };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let mut in_stderr = false;
    for line in text.lines() {
        match line {
            "--- stderr ---" => in_stderr = true,
            _ if line.starts_with("--- exit ") && line.ends_with(" ---") => break,
            _ if in_stderr => stderr.push(line.to_string()),
            _ => stdout.push(line.to_string()),
        }
    }
    Ok(DoneAnswer {
        id: id.to_string(),
        tool: tool.to_string(),
        cli,
        quiet: args.iter().any(|arg| *arg == "-q" || *arg == "--quiet"),
        stdout,
        stderr,
    })
}
