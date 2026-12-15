//! `suspects_handler_args`: the checked `<program> suspects` options as `handle_suspects`'s arguments (fork
//! resolution/extension.ts `registerSuspectsCommand`, its limit and edges checks).

use super::suspects_cli_args::SuspectsCliArgs;
use ::tool_suspects_handler::handlers::suspects::{parse_edges, parse_limit, DEFAULT_MAX_EDGES};
use serde_json::{Map, Value};

/// The CLI's target limit when `--limit` is absent (the MCP tool's is `MCP_DEFAULT_LIMIT`), as the fork's
/// `CLI_DEFAULT_LIMIT`.
const CLI_DEFAULT_LIMIT: u64 = 50;

/// `limit` (50 when absent, else the raw string), `maxEdgesPerTarget` (`DEFAULT_MAX_EDGES` when absent, else the
/// raw string) and `format` (`json` with `--json`, else `text`). A given value is checked first with the
/// handler's own parser, the limit before the edges; a refused one is the whole `✗` stderr line, without its
/// newline, naming the raw value.
pub fn suspects_handler_args(args: &SuspectsCliArgs) -> Result<Map<String, Value>, String> {
    let limit = match &args.limit {
        None => Value::from(CLI_DEFAULT_LIMIT),
        Some(raw) => {
            let value = Value::String(raw.clone());
            if parse_limit(&value).is_err() {
                return Err(format!("✗ --limit must be a positive integer or \"all\", got \"{raw}\"."));
            }
            value
        }
    };
    let edges = match &args.edges {
        None => Value::from(DEFAULT_MAX_EDGES),
        Some(raw) => {
            let value = Value::String(raw.clone());
            if parse_edges(&value).is_err() {
                return Err(format!("✗ --edges must be a non-negative integer, got \"{raw}\"."));
            }
            value
        }
    };
    let format = if args.json { "json" } else { "text" };
    Ok(Map::from_iter([
        ("limit".to_string(), limit),
        ("maxEdgesPerTarget".to_string(), edges),
        ("format".to_string(), Value::from(format)),
    ]))
}
