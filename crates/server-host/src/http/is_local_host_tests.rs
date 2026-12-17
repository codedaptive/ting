// codechi:test zut
use super::is_local_host;

#[test]
fn only_this_machine_s_names_with_an_optional_port_are_local() {
    for (host, local) in [
        ("127.0.0.1", true),
        ("127.0.0.1:8080", true),
        ("localhost", true),
        ("LocalHost:1", true),
        ("[::1]", true),
        ("[::1]:65535", true),
        ("127.0.0.1:", false),
        ("127.0.0.1:65536", false),
        ("127.0.0.1:+80", false),
        ("localhost:80/x", false),
        ("[::1]x", false),
        ("::1", false),
        ("127.0.0.2", false),
        ("localhost.evil.example", false),
        ("evil.example", false),
        ("", false),
    ] {
        assert_eq!(is_local_host(host), local, "{host}");
    }
}
