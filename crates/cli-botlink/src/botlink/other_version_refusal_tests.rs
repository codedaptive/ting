// codechi:test zut
use super::other_version_refusal;

#[test]
fn the_refusal_names_the_endpoint_and_both_versions() {
    let cases = [
        (
            "/tmp/ccting/server.sock",
            "1.2.3",
            "1.2.4",
            "the Ting server on /tmp/ccting/server.sock runs version 1.2.3, not 1.2.4",
        ),
        (
            "http://127.0.0.1:8080/mcp",
            "0.0.0-other",
            "0.9.0",
            "the Ting server on http://127.0.0.1:8080/mcp runs version 0.0.0-other, not 0.9.0",
        ),
    ];
    for (endpoint, theirs, version, expected) in cases {
        assert_eq!(other_version_refusal(endpoint, theirs, version), expected, "endpoint {endpoint}");
    }
}
