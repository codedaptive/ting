// codechi:test zut
use super::ClientPeers;

#[test]
fn zut_peers_without_scope_differ_from_peers_told_none() {
    let untold = ClientPeers {
        pid: 1,
        host_pid: None,
        launch_dir: None,
        focus: None,
        tools: None,
        session: None,
        tokens_saved: None,
        control: false,
    };
    let told = ClientPeers {
        tools: Some(String::new()),
        ..untold.clone()
    };
    assert_ne!(untold, told);
}
