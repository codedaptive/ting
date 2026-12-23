// codechi:test zut
use crate::done::lineage::rule_81_form;

#[test]
fn zut_rule_81_form() {
    let message = "{\"message\":\"reduce depth\"}\n--- exit 1 ---\n";
    let status = "{\"message\":\"different wording\"}\n--- exit 0 ---\n";
    for (command, raw, error) in [
        ("query", message, None),
        ("callers", message, None),
        ("explore", "{\"message\":\"ok\"}\n--- stderr ---\nwarning\n--- exit 1 ---\n", None),
        ("status", status, None),
        ("call-status", status, None),
        ("call-status", message, None),
        ("call-status", "{\"message\":\"x\"}\n--- exit 75 ---\n", Some("exit 75, want 0 or 1")),
        ("call-search", status, None),
        ("call-search", message, None),
        ("call-search", "{\"results\":[]}\n--- exit 0 ---\n", Some("keys [results], want only message")),
        ("prompt-hook", "--- exit 0 ---\n", None),
        ("prompt-hook", status, Some("stdout is not empty")),
        ("prompt-hook", "--- exit 1 ---\n", Some("exit 1, want 0")),
        ("status", message, Some("exit 1, want 0")),
        ("query", "{\"results\":[],\"indexState\":[{}]}\n--- exit 0 ---\n", Some("exit 0, want 1")),
        ("query", "{}\n{}\n--- exit 1 ---\n", Some("stdout is not one JSON object")),
        ("query", "[]\n--- exit 1 ---\n", Some("stdout is not one JSON object")),
        ("query", "{\"message\":9}\n--- exit 1 ---\n", Some("message is not a string")),
        ("status", "{\"indexState\":[],\"message\":\"x\"}\n--- exit 0 ---\n",
            Some("keys [indexState, message], want only message")),
        ("status", "{}\n--- exit 0 ---\n", Some("keys [], want only message")),
        ("query", "{\"message\":\"hi\"}\n", Some("no exit line")),
    ] {
        assert_eq!(rule_81_form(command, raw).err().as_deref(), error, "{command}: {raw}");
    }
}
