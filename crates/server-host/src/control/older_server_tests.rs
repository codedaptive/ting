// codechi:test zut
use super::OlderServer;

#[test]
fn the_outcomes_are_distinct() {
    assert_ne!(OlderServer::Stopped, OlderServer::NoServer);
    assert_ne!(OlderServer::Kept, OlderServer::NoServer);
}
