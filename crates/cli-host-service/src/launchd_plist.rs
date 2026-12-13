//! `launchd_plist`: the LaunchAgent that runs the server at login and keeps it running.

use super::service_env::service_env;
use super::service_label::SERVICE_LABEL;
use std::path::Path;

/// The plist for `com.codedaptive.ccting`: it runs `<binary> serve --mcp` with `service_env`'s variables in the
/// state dir, appends its output to `<state_dir>/server.log`, and has `RunAtLoad` and `KeepAlive`, so launchd starts
/// the server at login and restarts it whenever it exits. Each value is XML-escaped.
pub(crate) fn launchd_plist(binary: &Path, state_dir: &Path) -> String {
    let binary = xml_escape(&binary.display().to_string());
    let state = xml_escape(&state_dir.display().to_string());
    let env: String = service_env(state_dir)
        .iter()
        .map(|(name, value)| format!("\t\t<key>{}</key>\n\t\t<string>{}</string>\n", xml_escape(name), xml_escape(value)))
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\">\n\
<dict>\n\
\t<key>Label</key>\n\
\t<string>{SERVICE_LABEL}</string>\n\
\t<key>ProgramArguments</key>\n\
\t<array>\n\
\t\t<string>{binary}</string>\n\
\t\t<string>serve</string>\n\
\t\t<string>--mcp</string>\n\
\t</array>\n\
\t<key>EnvironmentVariables</key>\n\
\t<dict>\n\
{env}\
\t</dict>\n\
\t<key>WorkingDirectory</key>\n\
\t<string>{state}</string>\n\
\t<key>StandardOutPath</key>\n\
\t<string>{state}/server.log</string>\n\
\t<key>StandardErrorPath</key>\n\
\t<string>{state}/server.log</string>\n\
\t<key>RunAtLoad</key>\n\
\t<true/>\n\
\t<key>KeepAlive</key>\n\
\t<true/>\n\
</dict>\n\
</plist>\n"
    )
}

/// The five characters XML gives entities for, so a path holding one stays one string value.
fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}
