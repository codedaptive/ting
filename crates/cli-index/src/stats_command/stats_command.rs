use super::{help, parse_stats_args};
use cli_support::{ask_server_command, ControlFailure, GlyphChoice, Glyphs};
use server_core::protocol::CliCommandRequest;
use std::io::Write;
use std::path::Path;

pub fn stats_command(args: &[String], cwd: &Path, g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match parse_stats_args(args) {
        Ok(None) => return i32::from(out.write_all(help().as_bytes()).is_err()),
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
        Ok(Some(_)) => {}
    }
    let request = CliCommandRequest {
        command: "stats".into(),
        args: args.to_vec(),
        launch_dir: cwd.to_owned(),
        start: cwd.to_owned(),
        start_is_root: false,
        folder: None,
        glyphs: serde_json::json!(GlyphChoice::of(g)),
        env: Default::default(),
        stdin: None,
    };
    let reason = match ask_server_command(&|name| std::env::var(name).ok(), &request, out, err) {
        Ok(code) => return code,
        Err(ControlFailure::Failed(why)) => why,
        Err(ControlFailure::NotInitialized | ControlFailure::NotInitializedWithUnreadLineage) => {
            "Ting not initialized".into()
        }
    };
    let _ = writeln!(err, "{} Failed to get stats: {reason}", g.colors.paint(g.colors.red, g.err));
    1
}
