use crate::test_out::SharedOut;
use ::cli_support_terminal::glyphs_for_terminal;
use cli_host_server::serve_command;
use ::cli_support_server::ServeEnv;
use ::server_core_tools::protocol::ToolRegistry;
use std::io::Cursor;
use std::path::Path;

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

/// Runs `serve` with `input` on stdin; returns (exit code, stdout, stderr).
fn serve(a: &[&str], interactive: bool, input: &str) -> (i32, String, String) {
    serve_in(&ServeEnv::default(), a, interactive, input)
}

/// `serve` as `serve`, in the environment `env`.
fn serve_in(env: &ServeEnv, a: &[&str], interactive: bool, input: &str) -> (i32, String, String) {
    let out = SharedOut::default();
    let mut err = Vec::new();
    let tmp = std::env::temp_dir();
    let code = serve_command(
        &args(a),
        Path::new(&tmp),
        ToolRegistry::new(),
        env,
        interactive,
        Cursor::new(input.to_string()),
        out.clone(),
        &mut err,
    );
    (code, out.text(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_with_mcp_a_state_dir_it_cannot_name_fails_naming_the_bad_value() {
    // (CCTING_STATE_DIR, text the one stderr line names). No HOME and no XDG_STATE_HOME in either row. The
    // startup alarm is off: the session is refused before it reads stdin, and the alarm would end the test process.
    let rows: [(Option<&str>, &str); 2] =
        [(None, "set CCTING_STATE_DIR"), (Some("relative/state"), "(it is \"relative/state\")")];
    for (state_dir, named) in rows {
        let env = ServeEnv {
            state_dir: state_dir.map(String::from),
            startup_handshake: Some("0".into()),
            ..ServeEnv::default()
        };
        let (code, out, err) = serve_in(&env, &["--mcp"], false, "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n");
        assert_eq!((code, out.as_str()), (1, ""), "{state_dir:?}: {err}");
        let line = err.strip_prefix(&format!("{} ", glyphs_for_terminal().err)).unwrap_or_else(|| panic!("{err}"));
        assert!(line.contains(named) && line.ends_with('\n') && line.lines().count() == 1, "{state_dir:?}: {err}");
    }
}

#[test]
fn without_mcp_it_prints_the_info_text_and_succeeds() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (code, out, err) = serve(&[], false, "");
    assert_eq!(code, 0);
    assert!(out.is_empty());
    assert!(
        err.contains("Use --mcp flag to start the MCP server"),
        "{err}"
    );
}

#[test]
fn on_a_terminal_it_explains_instead_of_waiting() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (code, out, err) = serve(
        &["--mcp"],
        true,
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n",
    );
    assert_eq!(code, 0);
    assert!(out.is_empty());
    assert!(err.contains("you don't run it yourself"), "{err}");
}

#[test]
fn a_bad_option_or_focus_fails_with_the_message() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (code, out, err) = serve(&["--mcp", "--bogus"], false, "");
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(err, "error: unknown option '--bogus'\n");
    let (code, _, err) = serve(&["--mcp", "--focus", "/abs"], false, "");
    assert_eq!(code, 1);
    assert_eq!(
        err,
        format!(
            "{} --focus /abs is an absolute path; give a directory relative to the repository root\n",
            glyphs_for_terminal().err
        )
    );
    let (code, _, err) = serve(&["--mcp", "--focus", "../up"], false, "");
    assert_eq!(code, 1);
    assert!(err.contains("leaves the repository root"), "{err}");
}
