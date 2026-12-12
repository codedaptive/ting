use ::cli_host::{install_command, uninstall_command, InstallEnv};
use std::io::{IsTerminal, Write};

pub fn run_install(command: &str, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let env = match InstallEnv::from_process(
        &|name| std::env::var(name).ok(),
        ::shared::sensitive_path::real_home(),
        std::env::current_exe().ok(),
        std::env::current_dir().ok(),
        std::io::stdin().is_terminal(),
    ) {
        Ok(env) => env,
        Err(message) => {
            let _ = writeln!(err, "error: {message}");
            return 1;
        }
    };
    if command == "install" {
        install_command(args, &env, &mut std::io::stdin().lock(), out, err)
    } else {
        uninstall_command(args, &env, out, err)
    }
}
