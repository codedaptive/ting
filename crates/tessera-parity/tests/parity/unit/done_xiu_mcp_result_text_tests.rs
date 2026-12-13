use crate::done::xiu::mcp_result_text;

fn zut_mcp_result_text() {
    for (case, stdout, want) in [
        ("plain", r#"{"content":[{"type":"text","text":"{\"a\":1}"}]}"#, Some(("{\"a\":1}", false))),
        ("error", r#"{"content":[{"type":"text","text":"bad"}],"isError":true}"#, Some(("bad", true))),
        ("not an error", r#"{"content":[{"type":"text","text":"ok"}],"isError":false}"#, Some(("ok", false))),
        ("no content", r#"{"isError":true}"#, None),
        ("not JSON", "error: no such tool", None),
    ] {
        let got = mcp_result_text(stdout);
        assert_eq!(got.as_ref().ok().map(|(text, error)| (text.as_str(), *error)), want, "{case}: {got:?}");
    }
}

case_table! {
    zut_mcp_result_text,
}
