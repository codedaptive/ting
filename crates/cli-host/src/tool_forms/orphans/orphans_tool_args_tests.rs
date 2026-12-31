// codechi:test rit
use super::{orphans_cli_args::OrphansCliArgs, orphans_tool_args::orphans_tool_args};
use serde_json::json;

#[test]
fn zut_orphans_tool_args_carry_base_as_given_and_the_format() {
    let rows = [
        (None, false, Some("repo"), json!({"format": "text"})),
        (Some("C1"), false, None, json!({"base": "C1", "format": "text"})),
        (Some(""), false, None, json!({"base": "", "format": "text"})),
        (Some("C1"), true, Some("repo"), json!({"base": "C1", "format": "json"})),
    ];
    for (base, json, path, expected) in rows {
        let args = OrphansCliArgs { base: base.map(String::from), json, path: path.map(String::from) };
        assert_eq!(orphans_tool_args(&args), *expected.as_object().unwrap(), "{base:?} {json} {path:?}");
    }
}
