// codechi:test zut
use super::is_local_origin;

#[test]
fn only_http_or_https_origins_on_a_local_host_are_local() {
    for (origin, local) in [
        ("http://127.0.0.1", true),
        ("http://localhost:3000", true),
        ("https://[::1]:8443", true),
        ("https://localhost", true),
        ("http://localhost/", false),
        ("ftp://localhost", false),
        ("localhost", false),
        ("null", false),
        ("http://evil.example", false),
        ("http://127.0.0.1.evil.example", false),
        ("", false),
    ] {
        assert_eq!(is_local_origin(origin), local, "{origin}");
    }
}
