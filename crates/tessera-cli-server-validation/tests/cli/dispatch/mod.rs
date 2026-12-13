//! Real CLI dispatch across cli and its command crates, through the public in-process entry points.

mod cwd_route;
mod install_route;
mod run;

#[test]
fn command_routes_and_diagnostics() {
    check_cases![
        cwd_route::rit_every_version_spelling_prints_the_version_and_commit,
        cwd_route::rit_the_version_flags_ignore_what_follows_but_the_subcommand_does_not,
        cwd_route::rit_grep_blast_and_suspects_are_routed,
        cwd_route::rit_orphans_is_routed,
        cwd_route::usage,
        cwd_route::rit_status_and_checkpoint_keep_their_own_commands,
        install_route::usage,
        install_route::rit_install_unknown_option_is_refused_by_the_argument_parser,
        run::exit_codes,
        super::affected_route::rit_affected_dispatches_through_its_stdin_route,
        super::cli_support_resolve_project_path::rit_finds_the_schema_bearing_parent_or_returns_the_original_absolute_path,
    ];
}
