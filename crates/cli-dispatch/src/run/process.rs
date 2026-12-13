use super::*;

pub(super) fn run_navigation(command: &str, args: &[String]) -> i32 {
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(error) => {
            eprintln!("{} cannot read the working directory: {error}", glyphs_for_terminal().err);
            return 1;
        }
    };
    nav_command(command, args, &cwd, &glyphs_for_terminal(),
        &mut std::io::stdout(), &mut std::io::stderr()).unwrap_or_else(|| {
        eprintln!("error: unknown command '{command}'");
        1
    })
}

/// Runs `command` from the working directory on stdout and stderr when `cwd_route` routes it (`run_cwd_command`),
/// or `None` for a word it does not route, before the working directory is read. A working directory it cannot read
/// is the error line and exit 1, as for navigation.
pub(super) fn run_in_cwd(command: &str, args: &[String]) -> Option<i32> {
    cwd_route(command, args)?;
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(error) => {
            eprintln!("{} cannot read the working directory: {error}", glyphs_for_terminal().err);
            return Some(1);
        }
    };
    run_cwd_command(command, args, &cwd, &glyphs_for_terminal(), &mut std::io::stdout(), &mut std::io::stderr())
}

/// Runs `command` from the working directory with stdin, which `affected` reads only under `--stdin` and
/// `parse-check` reads always; a working directory it cannot read is the error line and exit 1, as for navigation.
pub(super) fn run_with_stdin(command: StdinCommand, args: &[String]) -> i32 {
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(error) => {
            eprintln!("{} cannot read the working directory: {error}", glyphs_for_terminal().err);
            return 1;
        }
    };
    command(args, &cwd, &glyphs_for_terminal(), &mut std::io::stdin().lock(), &mut std::io::stdout(),
        &mut std::io::stderr())
}

/// Runs the hidden `prompt-hook` on stdin, or on nothing when stdin is a terminal (the fork's `isTTY` check,
/// codegraph.ts:1701), from the working directory as `prompt_hook_in` handles it.
pub(super) fn run_prompt_hook(args: &[String]) -> i32 {
    let stdin = std::io::stdin();
    let mut input: Box<dyn std::io::Read> =
        if stdin.is_terminal() { Box::new(std::io::empty()) } else { Box::new(stdin.lock()) };
    let (glyphs, cwd) = (glyphs_for_terminal(), std::env::current_dir());
    prompt_hook_in(args, cwd, &mut *input, &glyphs, &mut std::io::stdout(), &mut std::io::stderr())
}

pub(super) fn run_maintenance(command: &str, args: &[String], env: &ServeEnv) -> i32 {
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(error) => { eprintln!("cannot read the working directory: {error}"); return 1; }
    };
    let stdin = std::io::stdin();
    let terminal = stdin.is_terminal();
    ::cli_index::index_maintenance_command(command, args, &cwd, env,
        &glyphs_for_terminal(), terminal, &mut stdin.lock(),
        &mut std::io::stdout(), &mut std::io::stderr())
}

pub(super) fn run_serve(args: &[String], env: &ServeEnv) -> i32 {
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(e) => {
            let err = glyphs_for_terminal().err;
            eprintln!("{err} cannot read the working directory: {e}");
            return 1;
        }
    };
    let stdin = std::io::stdin();
    let interactive = stdin.is_terminal();
    let mut stderr = std::io::stderr();
    serve_command(
        args,
        &cwd,
        tool_registry(),
        env,
        interactive,
        stdin.lock(),
        std::io::stdout(),
        &mut stderr,
    )
}
