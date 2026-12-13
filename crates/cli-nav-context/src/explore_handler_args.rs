//! The explore command's arguments as the explore handler reads them.

use cli_nav_support::js_parse_int;
use serde_json::{Map, Value};

/// Joins the query words with one space and adds `maxFiles` as `parseInt(value, 10)`
/// (`codegraph.ts:1607-1608` at `4fdda779`). A NaN count is left out: the handler reads
/// NaN as unset (`tools.ts:5254`, `NaN || default`). A positive infinite count goes out as
/// the largest finite number and a negative one as the smallest; the handler's clamp maps
/// each to its bound, as it would the infinity.
pub(super) fn explore_handler_args(parts: &[String], max_files: Option<&str>) -> Map<String, Value> {
    let mut args = Map::new();
    args.insert("query".to_string(), Value::from(parts.join(" ")));
    if let Some(count) = max_files.map(js_parse_int).filter(|count| !count.is_nan()) {
        args.insert("maxFiles".to_string(), Value::from(count.clamp(f64::MIN, f64::MAX)));
    }
    args
}
