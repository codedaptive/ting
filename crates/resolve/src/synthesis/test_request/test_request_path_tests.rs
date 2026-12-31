// codechi:test zit
//! `test_request_path` (4fdda779 tier-synthesizer.ts:1043-1056).

use super::{test_request_path, RequestPath};

#[test]
fn zut_test_request_path_cuts_and_segments_the_url() {
    for (raw, expected) in [
        (
            "/owners/new?x=1#f",
            Some((vec!["owners", "new"], "/owners/new")),
        ),
        ("/a#frag/b", Some((vec!["a"], "/a"))),
        (
            "http://localhost:8080/api/users",
            Some((vec!["api", "users"], "/api/users")),
        ),
        ("HTTPS://host", Some((vec![], "/"))),
        ("//cdn.example.com/x/", Some((vec!["x"], "/x"))),
        (
            "/owners/\0/edit",
            Some((vec!["owners", "*", "edit"], "/owners/${…}/edit")),
        ),
        ("/a/b\0c", Some((vec!["a", "*"], "/a/${…}"))),
        ("api/me", Some((vec!["api", "me"], "/api/me"))),
        ("", Some((vec![], "/"))),
        ("\0", None),
        ("/\0/\0", None),
    ] {
        let expected = expected.map(|(segs, display)| RequestPath {
            segs: segs.into_iter().map(String::from).collect(),
            display: display.to_string(),
        });
        assert_eq!(test_request_path(raw), expected, "{raw:?}");
    }
}
