use server_host_transport::daemon::ClientPeers;
use server_host_transport::http::peers_from_headers;

#[test]
fn peers_from_headers_maps_each_header_by_the_hello_rules() {
    let too_many = (0..65).map(|i| format!("d{i}")).collect::<Vec<_>>().join(",");
    let at_cap = (0..64).map(|i| format!("d{i}")).collect::<Vec<_>>().join(",");
    let rows: Vec<(&str, Option<&str>, Option<&str>, Option<&str>, ClientPeers)> = vec![
        ("nothing", None, None, None, peers(None, None, None)),
        ("absolute launch dir", Some("/repo/wt"), None, None, peers(Some("/repo/wt"), None, None)),
        ("relative launch dir", Some("repo/wt"), None, None, peers(None, None, None)),
        ("empty launch dir", Some(""), None, None, peers(None, None, None)),
        ("focus a,b", None, Some("a,b"), None, peers(None, Some(&["a", "b"]), None)),
        ("focus trimmed, empties dropped", None, Some(" a , ,b "), None, peers(None, Some(&["a", "b"]), None)),
        ("focus too many", None, Some(&too_many), None, peers(None, None, None)),
        ("tools one", None, None, Some("explore"), peers(None, None, Some("explore"))),
        ("tools told blank: no allowlist", None, None, Some(""), peers(None, None, Some(""))),
    ];
    for (name, launch_dir, focus, tools, want) in rows {
        assert_eq!(peers_from_headers(launch_dir, focus, tools), want, "{name}");
    }
    assert_eq!(peers_from_headers(None, Some(&at_cap), None).focus.map(|f| f.len()), Some(64), "focus at the cap");
}

fn peers(launch_dir: Option<&str>, focus: Option<&[&str]>, tools: Option<&str>) -> ClientPeers {
    ClientPeers {
        pid: 0,
        host_pid: None,
        launch_dir: launch_dir.map(Into::into),
        focus: focus.map(|f| f.iter().map(|d| d.to_string()).collect()),
        tools: tools.map(String::from),
        session: None,
        savings_line: false,
        control: false,
    }
}
