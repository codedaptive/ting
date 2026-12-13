//! The query command's JavaScript numeric limit.

use cli_nav_support::{js_parse_int, NavArgs};

/// Missing or empty limits use the fork's default of 10; nonempty invalid limits remain NaN.
pub(crate) fn query_limit(args: &NavArgs) -> f64 {
    js_parse_int(
        args.options
            .get("--limit")
            .map(String::as_str)
            .filter(|value| !value.is_empty())
            .unwrap_or("10"),
    )
}
