//! Attach command handlers and the nested repository check to the registry.

pub(super) fn register(registry: &mut super::ToolRegistry) {
    registry.set_cli_index_gate(Box::new(::cli_host_forms::ToolFormIndexGate(|start, root| {
        repo_state_worktrees::nested_repository_below(&shared_git::default_vcs(), start, root).map(|repo| repo.rel_path)
    })));
    for name in ["node", "files", "query", "callers", "callees", "impact", "implementations", "cycles"] {
        registry.register_cli_command(name, Box::new(::cli_nav_server::NavCliCommand(crate::rebuilding)));
    }
    registry.register_cli_command("checkpoint", Box::new(::cli_nav_checkpoint::CheckpointCliCommand(crate::rebuilding)));
    registry.register_cli_command("status", Box::new(cli_index_status::StatusCliCommand {
        mismatch: |start, root| repo_state_worktrees::detect_worktree_index_mismatch(&shared_git::default_vcs(), start, root),
        read: super::status::read_facts,
    }));
    registry.register_cli_command("context", Box::new(::cli_nav_context::ContextCliCommand(crate::rebuilding)));
    registry.register_cli_command("affected", Box::new(::cli_nav_affected::AffectedCliCommand(crate::rebuilding)));
    registry.register_cli_command("grep", Box::new(::cli_host_grep::GrepCliCommand));
    registry.register_cli_command("prompt-hook", Box::new(cli_host_hook::PromptHookCliCommand::new(
        |home, folder| Box::new(cli_host_engine::StoreProbes { home, folder }),
        |projects, folder| Box::new(cli_host_engine::ServedHookEngine {
            projects, folder,
            index: |project| Box::new(cli_host_hook_index::IndexedHookIndex {
                project,
                mismatch: |project, cwd| repo_state_worktrees::detect_worktree_index_mismatch(
                    project.vcs().as_ref(), cwd, project.root(),
                ),
                explore: super::handle_explore,
            }),
        }),
    )));
}
