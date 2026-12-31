// codechi:test rit
use super::Session;
use ::server_core::protocol::ToolRegistry;

#[test]
fn zut_with_control_client_sets_the_flag_it_is_given() {
    let session = Session::new(None, &[], ToolRegistry::new()).with_control_client(true);
    assert!(session.control_client);
    assert!(!session.with_control_client(false).control_client);
}
