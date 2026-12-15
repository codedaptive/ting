use cli_nav_affected::affected_command;
use cli_request_fake::no_contact;
use cli_support_requests::Server;
use cli_support_terminal::ASCII_GLYPHS;
use cli_request_api::ControlFailure;
use std::path::Path;
use tool_protocol::CliCommandAnswer;

fn run(server: &Server, args: &[&str], mut input: &[u8]) -> (i32, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let args = args.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let code = affected_command(server, &args, Path::new("/repo"), &ASCII_GLYPHS, &mut input, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn help_parse_errors_and_unreadable_input_finish_locally() {
    let (code, out, err) = run(&no_contact(), &["--help"], &[]);
    assert_eq!(code, 0);
    assert!(out.contains(" affected [options] [files...]") && err.is_empty());
    for (args, diagnostic) in [("--invalid", "unknown option"), ("--stdin", "[ERR] Affected analysis failed: ")] {
        let (code, out, err) = run(&no_contact(), &[args], &[255]);
        assert_eq!(code, 1);
        assert!(out.is_empty() && err.contains(diagnostic), "{err}");
    }
}

#[test]
fn stdin_is_sent_only_when_requested_and_the_server_status_is_preserved() {
    let server = Server {
        command: |_, request| {
            assert_eq!(request.command, "affected");
            assert_eq!(request.launch_dir, Path::new("/repo"));
            if let Some(text) = &request.stdin {
                assert_eq!(text, "one\ntwo\n");
                assert_eq!(request.start, Path::new("/repo/sub"));
                assert_eq!(request.args, ["--stdin", "-p", "sub"]);
                Ok(CliCommandAnswer { exit_code: 3, stdout: "answer".into(), stderr: "note".into() })
            } else if request.args.is_empty() {
                Err(ControlFailure::NotInitialized)
            } else {
                Err(ControlFailure::Failed("offline".into()))
            }
        },
        ..no_contact()
    };
    assert_eq!(run(&server, &["--stdin", "-p", "sub"], b"one\ntwo\n"), (3, "answer".into(), "note".into()));
    assert_eq!(run(&server, &[], &[255]), (1, "".into(), "[ERR] Ting not initialized in /repo\n".into()));
    assert_eq!(run(&server, &["a.rs"], &[255]), (1, "".into(), "[ERR] Affected analysis failed: offline\n".into()));
}
