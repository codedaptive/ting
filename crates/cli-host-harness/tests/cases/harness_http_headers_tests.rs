use cli_host_harness::Harness;

#[test]
fn zut_each_harness_fills_the_headers_its_own_way() {
    let rows = [
        (Harness::Claude, Some([("Ccting-Launch-Dir", "${PWD}"), ("Ccting-Tools", "${CCTING_MCP_TOOLS:-}"), ("Ccting-Session", "${CODETEAM_SESSION:-}")])),
        (Harness::Grok, None),
        (Harness::Cursor, None),
        (Harness::Codex, Some([("Ccting-Launch-Dir", "PWD"), ("Ccting-Tools", "CCTING_MCP_TOOLS"), ("Ccting-Session", "CODETEAM_SESSION")])),
    ];
    for (harness, expected) in rows {
        assert_eq!(harness.http_headers(), expected, "{harness:?}");
    }
}
