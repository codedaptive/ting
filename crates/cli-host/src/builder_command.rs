use crate::tool_forms::command_help;
use ::cli_support::ServeEnv;
use ::server_host::daemon::state_dir;
use ::builder_process::run_builder;
use ::builder_process::BuilderProcessOptions;
use std::io::{Read, Write};

const BUILDER_OPTIONS: [(&str, &str); 1] = [("-h, --help", "display help for command")];

pub fn builder_command<R, W>(args: &[String], env: &ServeEnv, stdin: R, mut stdout: W, err: &mut dyn Write) -> i32
where
    R: Read + Send + 'static,
    W: Write + Send + 'static,
{
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        return command_help("builder", &BUILDER_OPTIONS, &mut stdout, err);
    }
    if let Some(unknown) = args.first() {
        let _ = writeln!(err, "error: unknown option '{unknown}'");
        return 1;
    }
    match state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref()) {
        Ok(dir) => {
            ::host_lock::writer::set_writer_state_dir(&dir);
            let mut options = BuilderProcessOptions::new(dir);
            options.service.worker = env.builder_program.as_ref().map(|program| ::builder::WorkerCommand {
                program: program.clone(),
                args: vec!["worker".into()],
                envs: vec![],
            });
            run_builder(stdin, stdout, options)
        }
        Err(why) => {
            let _ = writeln!(err, "error: {why}");
            1
        }
    }
}
