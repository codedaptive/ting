//! `systemd_unit`: the systemd user unit that runs the server at login and keeps it running.

use super::service_env::service_env;
use std::path::Path;

/// The unit for `ccting.service`: it runs `"<binary>" serve --mcp` with `service_env`'s variables in the state dir,
/// appends its output to `<state_dir>/server.log`, restarts it whenever it exits (`Restart=always`), and is wanted by
/// `default.target`, so enabling it starts it at login. Values are escaped for systemd: `%` is doubled everywhere
/// (specifiers), and inside the double quotes of `ExecStart` and `Environment` `\` and `"` are backslash-escaped and
/// `$` is doubled (variable expansion).
pub(crate) fn systemd_unit(binary: &Path, state_dir: &Path) -> String {
    let binary = quoted(&binary.display().to_string());
    let state = state_dir.display().to_string().replace('%', "%%");
    let env: String = service_env(state_dir).iter().map(|(name, value)| format!("Environment=\"{}\"\n", quoted(&format!("{name}={value}")))).collect();
    format!(
        "[Unit]\n\
Description=Ting MCP server (ccting)\n\
\n\
[Service]\n\
ExecStart=\"{binary}\" serve --mcp\n\
{env}\
WorkingDirectory={state}\n\
StandardOutput=append:{state}/server.log\n\
StandardError=append:{state}/server.log\n\
Restart=always\n\
\n\
[Install]\n\
WantedBy=default.target\n"
    )
}

/// `text` escaped for the inside of a double-quoted systemd value.
fn quoted(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"").replace('%', "%%").replace('$', "$$")
}
