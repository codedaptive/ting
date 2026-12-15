use cli_host_prompts::forward_prompt_hook;
use cli_support_terminal::ASCII_GLYPHS;
use std::io::{self, Read};
use std::path::Path;

struct PanicReader;
impl Read for PanicReader {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> { panic!("input was read") }
}

/// What `forward_prompt_hook` writes for `input` under `env`: exit code and out.
fn forward(input: &mut dyn Read, env: &dyn Fn(&str) -> Option<String>) -> (i32, String) {
    let mut out = Vec::new();
    let code = forward_prompt_hook(&cli_request_fake::no_contact(), Path::new("/work"), input, env, &ASCII_GLYPHS, &mut out);
    (code, String::from_utf8(out).unwrap())
}
#[test]
fn zut_both_kill_switches_end_with_0_without_reading_input() {
    for (key, value) in [("CCTING_NO_PROMPT_HOOK", "1"), ("CCTING_PROMPT_HOOK", "0")] {
        assert_eq!(forward(&mut PanicReader, &|name| (name == key).then(|| value.into())), (0, String::new()), "{key}");
    }
}

#[test]
fn quiet_request_keeps_payload_home_and_folder_and_drops_diagnostics() {
    let env = |key: &str| match key {
        "CCTING_STATE_DIR" => Some("/state".into()),
        "CCTING_DIR" => Some(".custom".into()),
        "HOME" => Some("/home/user".into()),
        _ => None,
    };
    let server = cli_support_requests::Server {
        quiet: |state, request| {
            assert_eq!(state, Path::new("/state"));
            assert_eq!(request.command, "prompt-hook");
            assert_eq!(request.start, Path::new("/work"));
            assert_eq!(request.launch_dir, request.start);
            assert_eq!(request.folder.as_deref(), Some(".custom"));
            assert_eq!(request.stdin.as_deref(), Some("input\n"));
            assert_eq!(request.env["HOME"], "/home/user");
            Ok(tool_protocol::CliCommandAnswer { stdout: "context".into(), stderr: "warning".into(), exit_code: 1 })
        },
        ..cli_request_fake::no_contact()
    };
    let mut out = Vec::new();
    let code = forward_prompt_hook(&server, Path::new("/work"), &mut &b"input\n"[..], &env, &ASCII_GLYPHS, &mut out);
    assert_eq!((code, out.as_slice()), (0, &b"context"[..]));
}
