//! The entry point for a binary: the command line to an exit code.

use ::cli_botlink::botlink::botlink_argv;
use ::cli_botlink::botlink::botlink_command;
use ::cli_support::ServeEnv;
use ::cli_nav::nav_commands::nav_command;
use ::cli_nav::nav_commands::support::strip_color_flags;
use ::cli_host::builder_command;
use ::cli_host::daemon_command;
use ::cli_support::glyphs_for_terminal;
use ::cli_host::serve_command;
use ::cli_host::worktree_hook_command;
use ::server_host::proxy::current_parent_pid;
use ::shared::PROGRAM_NAME;
use crate::cwd_route::cwd_route;
use crate::help_route::help_route;
use crate::help_route_type::HelpRoute;
use crate::stdin_route::{stdin_route, StdinCommand};
use crate::write_program_help::write_program_help;
use crate::prompt_hook_in::prompt_hook_in;
use crate::registry::tool_registry;
use crate::run_cwd_command::run_cwd_command;
use std::io::IsTerminal;

/// Runs the command line `args` (without the program name) and returns the process exit code, for a binary
/// whose `main` is `std::process::exit(crate::run(std::env::args().skip(1).collect()))`. `serve` runs
/// with the process's working directory, environment (`ServeEnv`, with this binary as the index builder's
/// program), stdio and the tool registry (`cli::registry::tool_registry`), whose tools answer from
/// the projects' indexes. `daemon` (alias `daemons`)
/// shows or stops the machine server. `botlink` (also run when the binary is invoked as `<program>-botLink`,
/// `botlink_argv`) runs one MCP operation against the machine server from the working directory, printing one
/// JSON value. `worktree-hook` runs the hook on stdio. `builder` runs the index builder of the state dir on
/// stdio until stdin closes (the process the server's `BuilderClient` starts). `init`, `uninit`, `index` and
/// `sync` maintain a project's index through owner APIs. `node`, `files`, `callers`, `callees`, `impact` and `query`
/// navigate an existing index; `status` reports an index's statistics, `checkpoint` its freshness and `unlock` repairs
/// its lock file; each accepts `-h` or `--help` for command help. `grep`, `blast`, `suspects` and `orphans` are the CLI
/// forms of those tools, and `symbol`, `symbols-in`, `changed`, `references`, `reachable`, `orphaned-by`,
/// `module-path`, `imports` and `inline-check` the CLI forms of `symbol`, `symbols_in`,
/// `changed`, `references`, `reachable`, `orphaned_by`,
/// `module_path`, `imports` and `inline_check`, and `parse-check` the CLI form of
/// `parse_check`,
/// reading the file's text from stdin (each of these ten also accepts `-h` or `--help`); `implementations` and `cycles` navigate an existing index, `explore` and `context` print the
/// explore tool's and the context builder's answers, and `affected` lists the test files changed files reach (reading
/// more changed files from stdin under `--stdin`). `project` lists, pins, unpins and unregisters registered projects. The hidden `prompt-hook` is Claude Code's
/// `UserPromptSubmit` hook, reading its payload from stdin. `install` places the binary, its links and the harness
/// wiring, and `uninstall` removes what install recorded. `version` prints the version and the build commit,
/// `<version> (<commit>)`; `-v` and `-version`
/// print it whatever follows them (the fork's intercept, codegraph.ts:170-173), and so do `--version` and `-V`
/// (commander's `.version()`, codegraph.ts:163-168, :225). Every exact `--color` or
/// `--no-color` token is removed before dispatch. `--help`, `-h` and a bare `help` print the program help
/// (`cli_support::program_help`) and return 0, or 1 when stdout refuses the write; `help <command>` runs
/// `<command> --help`. A run with no command prints a usage line to stderr; an unknown command or option prints an
/// error to stderr. Both return 1.
pub fn run(args: Vec<String>) -> i32 {
    // First, before anything can take time: a launcher killed in the next moments re-parents this process,
    // and the parent-pid watchdog must compare against the parent it was started by.
    let parent_pid = current_parent_pid();
    let args = botlink_argv(std::env::args().next().as_deref(), strip_color_flags(args));
    let Some(command) = args.first() else {
        eprintln!(
            "Usage: {PROGRAM_NAME} serve --mcp [--focus <dir>]... [-p <path>] | {PROGRAM_NAME} daemon [--stop] | {PROGRAM_NAME} \
botlink ping|list|call|rpc | {PROGRAM_NAME} worktree-hook | {PROGRAM_NAME} builder | {PROGRAM_NAME} init|uninit|index|sync [path] \
| {PROGRAM_NAME} node|files|callers|callees|impact [args]"
        );
        return 1;
    };
    if command == "worktree-hook" {
        return worktree_hook_command(&mut std::io::stdin().lock(), &mut std::io::stdout().lock());
    }
    let mut env = ServeEnv::from_process(&|name| std::env::var(name).ok(), parent_pid);
    env.builder_program = std::env::current_exe().ok();
    dispatch_command(command, &args[1..], &env)
}

fn dispatch_command(command: &str, args: &[String], env: &ServeEnv) -> i32 {
    match help_route(command, args) {
        Some(HelpRoute::Program) => return write_program_help(&mut std::io::stdout().lock()),
        Some(HelpRoute::Command(name)) => return dispatch_command(name, &["--help".to_string()], env),
        None => {},
    }
    if let Some(code) = run_in_cwd(command, args) {
        return code;
    }
    if let Some(named) = stdin_route(command) {
        return run_with_stdin(named, args);
    }
    match command {
        "botlink" => {
            let cwd = std::env::current_dir().ok();
            let (mut stdin, mut stdout) = (std::io::stdin().lock(), std::io::stdout().lock());
            botlink_command(args, env, cwd.as_deref(), &mut stdin, &mut stdout)
        },
        "daemon" | "daemons" => {
            let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
            daemon_command(args, env, &glyphs_for_terminal(), &mut out, &mut err)
        },
        "builder" => {
            // The handles, not their locks: `run_builder` reads stdin on its own thread, so the streams are 'static.
            builder_command(env, std::io::stdin(), std::io::stdout(), &mut std::io::stderr())
        },
        "init" | "uninit" | "index" | "sync" => run_maintenance(command, args, env),
        "serve" => run_serve(args, env),
        "prompt-hook" => run_prompt_hook(args),
        "project" => crate::run_project::run_project(args, env),
        "install" | "uninstall" => crate::run_install::run_install(command, args, &mut std::io::stdout(), &mut std::io::stderr()),
        "node" | "files" | "tests" | "callers" | "callees" | "impact" | "query" => run_navigation(command, args),
        _ => {
            if command.starts_with('-') {
                eprintln!("error: unknown option '{command}'");
            } else {
                eprintln!("error: unknown command '{command}'");
            }
            1
        },
    }
}

fn run_navigation(command: &str, args: &[String]) -> i32 {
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
fn run_in_cwd(command: &str, args: &[String]) -> Option<i32> {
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
fn run_with_stdin(command: StdinCommand, args: &[String]) -> i32 {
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
fn run_prompt_hook(args: &[String]) -> i32 {
    let stdin = std::io::stdin();
    let mut input: Box<dyn std::io::Read> =
        if stdin.is_terminal() { Box::new(std::io::empty()) } else { Box::new(stdin.lock()) };
    let (glyphs, cwd) = (glyphs_for_terminal(), std::env::current_dir());
    prompt_hook_in(args, cwd, &mut *input, &glyphs, &mut std::io::stdout(), &mut std::io::stderr())
}

fn run_maintenance(command: &str, args: &[String], env: &ServeEnv) -> i32 {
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

fn run_serve(args: &[String], env: &ServeEnv) -> i32 {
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
