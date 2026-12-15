#[test]
fn blocked_state_directory() {
    let file = std::env::current_exe().unwrap();
    let request = ();
    let server = cli_request_fake::empty::<_, (), ()>();
    cli_request_api::contract(&server, &request, &file);
    let root = file.parent().unwrap();
    for send in [server.command, server.quiet] {
        assert_eq!(send(root, &request), Err(cli_request_api::ControlFailure::NotInitialized));
    }
    let tool = (server.tool)(root, "node", Default::default(), root, None);
    assert_eq!(tool, Err(cli_request_api::ControlFailure::NotInitialized));
}

#[test]
fn local_commands_cannot_contact_the_server() {
    use std::panic::catch_unwind;
    let server = cli_request_fake::no_contact::<(), (), ()>();
    let root = std::path::Path::new("/work");
    for send in [server.command, server.quiet] {
        assert!(catch_unwind(|| send(root, &())).is_err());
    }
    assert!(catch_unwind(|| (server.tool)(root, "node", Default::default(), root, None)).is_err());
    assert!(catch_unwind(|| (server.rebuilding)(root, None)).is_err());
}
