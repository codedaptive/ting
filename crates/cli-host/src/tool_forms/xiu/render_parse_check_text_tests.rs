// codechi:test zut
use super::render_parse_check_text::render_parse_check_text;
use serde_json::json;

#[test]
fn zut_render_parse_check_text() {
    let rows = [
        (json!({"parses": true}), "parses\n"),
        (
            json!({"parses": false, "errors": [], "unsupported": "Ting does not parse this kind of file."}),
            "no check: Ting does not parse this kind of file.\n",
        ),
        (
            json!({"parses": false, "errors": [
                {"line": 3, "col": 7, "message": "syntax error"},
                {"line": 9, "col": 1, "message": "missing \";\""}
            ]}),
            "does not parse\n  3:7  syntax error\n  9:1  missing \";\"\n",
        ),
    ];
    for (answer, want) in rows {
        assert_eq!(render_parse_check_text(&answer), want, "{answer}");
    }
}
