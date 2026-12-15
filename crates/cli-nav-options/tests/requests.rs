use cli_nav_options::ask_nav_server;
use cli_request_fake::NO_CONTACT;
use cli_support_requests::Server;
use cli_support_terminal::ASCII_GLYPHS;
use server_host_exchange::ControlFailure;
use std::path::Path;
use tool_protocol::CliCommandAnswer;

#[test]
fn navigation_forwards_the_launch_directory_and_reports_each_failure() {
    let server = Server {
        command: |_, request| {
            assert_eq!(request.args, ["-j"]);
            assert_eq!(request.start, Path::new("/repo/src"));
            assert_eq!(request.launch_dir, Path::new("/repo"));
            assert!(!request.start_is_root);
            assert!(request.stdin.is_none() && request.env.is_empty());
            match request.command.as_str() {
                "files" => Ok(CliCommandAnswer { exit_code: 2, stdout: "[]\n".into(), stderr: "note\n".into() }),
                "cycles" => Err(ControlFailure::NotInitialized),
                "query" => Err(ControlFailure::Failed("offline".into())),
                _ => unreachable!(),
            }
        },
        ..NO_CONTACT
    };
    for (name, status, output, diagnostic) in [
        ("files", 2, "[]\n", "note\n"),
        ("cycles", 1, "", "[ERR] Ting not initialized in /repo/src\n"),
        ("query", 1, "", "[ERR] Search failed: offline\n"),
    ] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = ask_nav_server(&server, name, &["-j".into()], Path::new("/repo/src"), Path::new("/repo"),
            &ASCII_GLYPHS, &mut out, &mut err);
        assert_eq!(code, status);
        assert_eq!(out, output.as_bytes());
        assert_eq!(err, diagnostic.as_bytes());
    }
}
