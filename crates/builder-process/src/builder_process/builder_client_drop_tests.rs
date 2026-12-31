// codechi:test rit
use super::builder_client_test_support::{script, ANSWERING};
use super::BuilderClient;
use ::host_lock::lockfile::is_process_alive;

mod integration {
    use super::*;

    #[test]
    fn a_dropped_client_stops_its_builder() {
        let client = BuilderClient::start(script(ANSWERING).0);
        let pid = client.pid().unwrap();
        let shared = client.shared.clone();
        drop(client);
        assert!(shared.lock().child.is_none(), "the builder exited within the stop wait");
        assert!(shared.lock().stopping);
        assert!(!is_process_alive(pid), "the child is gone and reaped");
    }
}
