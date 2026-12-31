// codechi:test rit
use ::server_host::http::pick_free_port;
use ::shared::test_repo::TempDir;
use std::net::{Ipv4Addr, TcpListener};

#[test]
fn zit_pick_free_port_records_a_free_port_once() {
    // No record: a free port is recorded and returned, and it is released, so the server can bind it later.
    let tmp = TempDir::new("http-port-pick");
    let file = tmp.path.join("http-port");
    let port = pick_free_port(&file).unwrap();
    assert_ne!(port, 0);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), format!("{port}\n"));
    TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap();

    // An existing record is returned as it is and left unchanged.
    let kept = TempDir::new("http-port-pick-kept");
    let file = kept.path.join("http-port");
    std::fs::write(&file, "4321\n").unwrap();
    assert_eq!(pick_free_port(&file).unwrap(), 4321);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "4321\n");
}
