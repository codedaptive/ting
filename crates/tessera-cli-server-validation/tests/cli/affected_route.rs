//! `affected` reaches its own command through `cli::run`'s stdin route, across the cli and cli-nav crates, and,
//! run as the built binary over an index `init` built, reads stdin only under `--stdin`.
//! The other public CLI dispatch cases live in the sibling `dispatch` module.

use crate::process_slot::process_slot;
use crate::repo::Repo;
use crate::cli_server::Server;

/// Two chains a test file reaches: src/util.ts <- src/helper.ts <- src/helper.test.ts, and
/// src/auth.ts <- src/auth.test.ts.
const FILES: &[(&str, &str)] = &[
    ("src/util.ts", "export function util(x: number){ return x + 1; }\n"),
    ("src/helper.ts", "import { util } from './util';\nexport function helper(){ return util(1); }\n"),
    ("src/helper.test.ts", "import { helper } from './helper';\ntest('t', () => helper());\n"),
    ("src/auth.ts", "export function parseToken(t: string){ return t.trim().length; }\n"),
    ("src/auth.test.ts", "import { parseToken } from './auth';\ntest('a', () => parseToken('x'));\n"),
];

pub(crate) fn rit_affected_dispatches_through_its_stdin_route() {
    // Before the arm, `affected` was an unknown command (1); its help needs no index and reads no stdin, and answers 0.
    // A missing or misordered stdin_route line in run.rs falls to the unknown-command arm and fails here.
    assert_eq!(::cli_dispatch::run(vec!["affected".to_string(), "--help".to_string()], &cli_dispatch::Host {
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
        }, &cli_request_fake::no_contact(), Box::new(cli_host_server::ProcessInstallSystem)), 0);
}

/// `affected src/auth.ts` with `src/util.ts` piped on stdin answers for its argument alone, and with `--stdin` for
/// both: each row's args, then the test files it prints, sorted.
pub(crate) fn zit_affected_reads_the_piped_stdin_only_under_the_stdin_flag() {
    let _slot = process_slot(false);
    let fixture = Repo::new("affected-route-stdin");
    let root = fixture.repo();
    for (path, source) in FILES {
        std::fs::write(root.join(path), source).unwrap();
    }
    let server = Server::new(fixture.dir.join("state"));
    let init = server.command(&root).args(["init", "-y"]).arg(&root).output().unwrap();
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));

    let rows: [(&[&str], &[&str]); 2] = [
        (&["affected", "src/auth.ts", "--quiet"], &["src/auth.test.ts"]),
        (&["affected", "src/auth.ts", "--stdin", "--quiet"], &["src/auth.test.ts", "src/helper.test.ts"]),
    ];
    for (args, expected) in rows {
        let output = crate::input::with_input(server.command(&root).args(args), b"src/util.ts\n");
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(0), "{args:?}: {stdout}{stderr}");
        // Under --quiet the completeness line and the `Index:` line end stderr (rules 45 and 53).
        let ends = stderr.lines().rev().take(2).collect::<Vec<_>>();
        let complete = |line: &str| line == "Complete." || line.starts_with("May be missing edges: ");
        assert!(
            matches!(ends.as_slice(), [index, line] if index.starts_with("Index: ") && complete(line)),
            "{args:?}: {stderr}"
        );
        let mut printed: Vec<&str> = stdout.lines().collect();
        printed.sort_unstable();
        assert_eq!(printed, expected, "{args:?}");
    }
}
