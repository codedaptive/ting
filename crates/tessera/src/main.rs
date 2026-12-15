//! Supply the machine server and installation operations to the command dispatcher.

fn main() {
    std::process::exit(cli_dispatch::run(
        std::env::args().skip(1).collect(),
        &cli_dispatch::Host {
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
        },
        &cli_support_requests::Server {
            command: server_host_control::control::ask_cli_command,
            quiet: server_host_control::control::ask_cli_command_quietly,
            tool: server_host_control::control::call_tool,
            rebuilding: cli_registry::rebuilding,
        },
        Box::new(cli_host_server::ProcessInstallSystem),
    ));
}
