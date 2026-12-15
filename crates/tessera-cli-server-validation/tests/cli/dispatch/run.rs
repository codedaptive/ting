//! Exit codes from the public dispatcher. The navigation tests also compare
//! complete output for the colour flags, which are removed before dispatch.

pub(super) fn exit_codes() {
    let rows: &[(&str, i32)] = &[
        ("no command", 1),
        ("bogus", 1),
        ("--mcp", 1),
        ("serve", 0), // Without --mcp, serve must not read stdin.
        ("botlink fetch", 64),
        ("--no-color", 1),
        ("--color --no-color", 1),
        ("bogus --color", 1),
        ("--help", 0),
        ("-h", 0),
        ("help", 0),
        ("help node", 0),
        ("help bogus", 1),
        ("status --help", 0),
        ("checkpoint --help", 0),
    ];
    crate::cases::table(rows, |words, &code| {
        let args = if words == "no command" { Vec::new() } else { words.split_whitespace().map(String::from).collect() };
        assert_eq!(::cli_dispatch::run(args, &cli_dispatch::Host {
            parent_pid: server_host_proxy::proxy::current_parent_pid,
            hook: cli_host_server::worktree_hook_command,
            builder: cli_host_server::builder_command,
            daemon: cli_host_server::daemon_command,
            savings: server_savings::read_estimates,
            botlink: cli_botlink_transport::botlink_command,
            maintenance: cli_index_maintenance::index_maintenance_command,
            serve: |args, cwd, env, interactive, input, output, errors| {
                cli_host_server::serve_command(
                    args, cwd, cli_registry::tool_registry(), env, interactive, input, output, errors,
                )
            },
        }, &cli_request_fake::no_contact(), Box::new(cli_host_server::ProcessInstallSystem)), code);
    });
}
