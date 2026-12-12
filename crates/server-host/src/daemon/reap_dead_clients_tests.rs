// codechi:test zit
#![cfg(unix)]

use super::{reap_dead_clients, ClientEntry, ClientPeers};
use std::collections::HashMap;
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::sync::Mutex;

fn peers(pid: u32) -> Option<ClientPeers> {
    Some(ClientPeers {
        pid,
        host_pid: None,
        launch_dir: None,
        focus: None,
        tools: None,
        session: None,
        tokens_saved: None,
        control: false,
    })
}

#[test]
fn closes_and_drops_only_clients_whose_peer_died() {
    let mut ends = Vec::new();
    let mut map = HashMap::new();
    for (id, who) in [(1, peers(9)), (2, peers(1)), (3, None)] {
        let (stream, other) = UnixStream::pair().unwrap();
        ends.push(other);
        map.insert(id, ClientEntry { stream, peers: who });
    }
    let clients = Mutex::new(map);
    assert_eq!(reap_dead_clients(&clients, &|pid| pid != 9), 1);
    let left: Vec<u64> = {
        let mut ids: Vec<u64> = clients.lock().unwrap().keys().copied().collect();
        ids.sort();
        ids
    };
    assert_eq!(left, vec![2, 3]);
    // The dead client's connection is closed, so its session ends.
    let mut byte = [0u8; 1];
    assert_eq!(ends[0].read(&mut byte).unwrap(), 0);
}
