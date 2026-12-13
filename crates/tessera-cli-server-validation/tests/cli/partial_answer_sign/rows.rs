use super::*;

fn routed() -> TestProject {
    project_with_source("pub fn alpha() {}\n", true, true, &[symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1)], &[])
}

const SHAPE_PROJECT: &[Row] = &[
    ("zit_cli_partial_implementations", "implementations", &["Shape"], "text"),
    ("zit_cli_partial_implementations_json", "implementations", &["Shape", "--json"], "json"),
    ("zit_cli_partial_implementations_info", "implementations", &["missing"], "text"),
    ("zit_cli_partial_implementations_info_json", "implementations", &["missing", "--json"], "info_json"),
];

const ROUTED: &[Row] = &[
    ("zit_cli_partial_node_symbol", "node", &["alpha"], "text"),
    ("zit_cli_partial_node_file", "node", &["-f", "inside/a.rs"], "text"),
    ("zit_cli_partial_node_json", "node", &["-f", "inside/a.rs", "--symbols-only", "--json"], "json"),
    ("zit_cli_partial_explore", "explore", &["alpha"], "text"),
    ("zit_cli_partial_suspects", "suspects", &[], "text"),
    ("zit_cli_partial_suspects_json", "suspects", &["--json"], "json"),
    ("zit_cli_partial_blast", "blast", &["--base", "HEAD"], "text"),
    ("zit_cli_partial_blast_json", "blast", &["--base", "HEAD", "--format", "json"], "json"),
    ("zit_cli_partial_orphans", "orphans", &["--base", "HEAD"], "text"),
    ("zit_cli_partial_orphans_json", "orphans", &["--base", "HEAD", "--json"], "json"),
];

const PROJECT: &[Row] = &[
    ("zit_cli_partial_files", "files", &[], "text"),
    ("zit_cli_partial_files_json", "files", &["--json"], "json"),
    ("zit_cli_partial_grep", "grep", &["alpha"], "text"),
    ("zit_cli_partial_grep_json", "grep", &["alpha", "--json"], "json"),
    ("zit_cli_partial_grep_zero", "grep", &["not_present"], "zero"),
    ("zit_cli_partial_callers", "callers", &["alpha"], "text"),
    ("zit_cli_partial_callers_json", "callers", &["alpha", "--json"], "json"),
    ("zit_cli_partial_callees", "callees", &["alpha"], "text"),
    ("zit_cli_partial_callees_json", "callees", &["alpha", "--json"], "json"),
    ("zit_cli_partial_impact", "impact", &["alpha"], "text"),
    ("zit_cli_partial_impact_json", "impact", &["alpha", "--json"], "json"),
    ("zit_cli_partial_query", "query", &["alpha"], "text"),
    ("zit_cli_partial_query_json", "query", &["alpha", "--json"], "json"),
    ("zit_cli_partial_context", "context", &["alpha"], "text"),
    ("zit_cli_partial_context_json", "context", &["alpha", "--format", "json"], "json"),
    ("zit_cli_partial_callers_not_present", "callers", &["not_present"], "text"),
];

#[test]
fn partial_command_answers() {
    crate::cases::run(&[
        ("implementations", || compare(shape_project, SHAPE_PROJECT)),
        ("routed commands", || compare(routed, ROUTED)),
        ("navigation", || compare(project, PROJECT)),
    ]);
}

#[test]
fn outside_paths_errors_and_hooks() {
    crate::cases::run(&[
        ("zit_cli_partial_node_outside_full", || outside("node", false)),
        ("zit_cli_partial_node_outside", || outside("node", true)),
        ("zit_cli_partial_files_outside_full", || outside("files", false)),
        ("zit_cli_partial_files_outside", || outside("files", true)),
        ("zit_cli_partial_grep_outside_full", || outside("grep", false)),
        ("zit_cli_partial_grep_outside", || outside("grep", true)),
        ("zit_cli_partial_implementations_outside", || graph_outside("implementations", false)),
        ("zit_cli_partial_implementations_outside_json", || graph_outside("implementations", true)),
        ("zit_cli_partial_impact_outside", || graph_outside("impact", false)),
        ("zit_cli_partial_impact_outside_json", || graph_outside("impact", true)),
        ("zit_cli_partial_callers_outside", || graph_outside("callers", false)),
        ("zit_cli_partial_implementations_error_has_no_sign", zit_cli_partial_implementations_error_has_no_sign),
        ("zit_cli_partial_error_has_no_sign", zit_cli_partial_error_has_no_sign),
        ("zit_cli_partial_hook", zit_cli_partial_hook),
        ("zit_cli_partial_hook_over_cap", zit_cli_partial_hook_over_cap),
        ("zit_prompt_hook_normal_is_quiet", crate::prompt_hook_quiet::zit_prompt_hook_normal_is_quiet),
        ("zit_prompt_hook_no_daemon_is_quiet", crate::prompt_hook_quiet::zit_prompt_hook_no_daemon_is_quiet),
        ("zit_prompt_hook_relative_state_dir_is_quiet", crate::prompt_hook_quiet::zit_prompt_hook_relative_state_dir_is_quiet),
        ("zit_prompt_hook_unverified_older_server_is_quiet", crate::prompt_hook_quiet::zit_prompt_hook_unverified_older_server_is_quiet),
    ]);
}
