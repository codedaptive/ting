// codechi:test zit
use super::LocalHttpUrl;

fn url(host: &str, port: u16, path: &str) -> Option<LocalHttpUrl> {
    Some(LocalHttpUrl {
        host: host.into(),
        port,
        path: path.into(),
    })
}

#[test]
fn only_a_plain_http_url_of_this_machines_loopback_is_accepted() {
    for (raw, want) in [
        ("http://127.0.0.1:4242/mcp", url("127.0.0.1", 4242, "/mcp")),
        ("http://localhost:4242/mcp", url("localhost", 4242, "/mcp")),
        ("HTTP://LocalHost:7/x?y=1", url("localhost", 7, "/x?y=1")),
        ("http://127.0.0.1:4242", url("127.0.0.1", 4242, "/mcp")),
        ("http://localhost/mcp", url("localhost", 80, "/mcp")),
        ("http://localhost:/", url("localhost", 80, "/")),
        ("http://127.0.0.1", url("127.0.0.1", 80, "/mcp")),
        ("https://127.0.0.1:4242/mcp", None),
        ("https://localhost/", None),
        ("ftp://127.0.0.1/", None),
        ("127.0.0.1:4242", None),
        ("http://example.com:4242/mcp", None),
        ("http://[::1]:4242/mcp", None),
        ("http://0.0.0.0:4242/mcp", None),
        ("http://127.0.0.2:4242/mcp", None),
        ("http://localhost.example.com/", None),
        ("http://user@127.0.0.1:4242/mcp", None),
        ("http://user:pw@localhost/", None),
        ("http://127.0.0.1:0/mcp", None),
        ("http://127.0.0.1:99999/mcp", None),
        ("http://127.0.0.1:42a/mcp", None),
        ("http://127.0.0.1:4242/m\0cp", None),
        ("http://127.0.0.1:4242/a b", None),
        ("http://127.0.0.1:4242/a\r\nX: y", None),
        ("http://", None),
        ("", None),
    ] {
        assert_eq!(LocalHttpUrl::parse(raw), want, "{raw:?}");
    }
}
