// codechi:test zit
use super::{peer_is_dead, ClientPeers};

fn peers(pid: u32, host_pid: Option<u32>) -> ClientPeers {
    ClientPeers {
        pid,
        host_pid,
        launch_dir: None,
        focus: None,
        tools: None,
        session: None,
        tokens_saved: None,
        control: false,
    }
}

#[test]
fn a_client_is_dead_when_its_proxy_or_its_host_is_gone() {
    let alive = |pid: u32| pid != 9;
    assert!(!peer_is_dead(&peers(1, None), &alive));
    assert!(!peer_is_dead(&peers(1, Some(2)), &alive));
    assert!(peer_is_dead(&peers(9, None), &alive));
    assert!(peer_is_dead(&peers(1, Some(9)), &alive));
}
