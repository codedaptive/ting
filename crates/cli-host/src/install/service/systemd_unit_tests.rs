// codechi:test zut
use super::systemd_unit::systemd_unit;
use std::path::Path;

const PLAIN: &str = r#"[Unit]
Description=Ting MCP server (ccting)

[Service]
ExecStart="/home/u/.local/bin/ccting" serve --mcp
Environment="CCTING_DAEMON_INTERNAL=1"
Environment="CCTING_LOGIN_SERVICE=1"
Environment="CCTING_STATE_DIR=/home/u/.local/state/ccting"
WorkingDirectory=/home/u/.local/state/ccting
StandardOutput=append:/home/u/.local/state/ccting/server.log
StandardError=append:/home/u/.local/state/ccting/server.log
Restart=always

[Install]
WantedBy=default.target
"#;

const ESCAPED: &str = r#"[Unit]
Description=Ting MCP server (ccting)

[Service]
ExecStart="/opt/a b/c%%\"d\\e$$/ccting" serve --mcp
Environment="CCTING_DAEMON_INTERNAL=1"
Environment="CCTING_LOGIN_SERVICE=1"
Environment="CCTING_STATE_DIR=/s/a b%%\"c$$"
WorkingDirectory=/s/a b%%"c$
StandardOutput=append:/s/a b%%"c$/server.log
StandardError=append:/s/a b%%"c$/server.log
Restart=always

[Install]
WantedBy=default.target
"#;

#[test]
fn zut_systemd_unit_runs_the_server_and_restarts_it() {
    for (binary, state_dir, expected) in [
        (r#"/opt/a b/c%"d\e$/ccting"#, r#"/s/a b%"c$"#, ESCAPED),
        ("/home/u/.local/bin/ccting", "/home/u/.local/state/ccting", PLAIN),
    ] {
        assert_eq!(systemd_unit(Path::new(binary), Path::new(state_dir)), expected, "{binary}");
    }
}
