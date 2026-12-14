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
fn outside_paths_full() {
    outside_paths(false);
}

#[test]
fn outside_paths_sparse() {
    outside_paths(true);
}

fn outside_paths(partial: bool) {
    let fixture = project();
    if partial {
        git(fixture.root(), &["sparse-checkout", "set", "inside"]);
        settle_index(fixture.root());
    }
    let _slot = crate::process_slot::process_slot(false);
    let server = primed(fixture.root());
    for command in ["node", "files", "grep"] {
        outside(&server, fixture.root(), command, partial);
    }
}

#[test]
fn implementations_outside() {
    graph_outside("implementations", "Shape", shape_project(), &[false, true]);
}

#[test]
fn impact_outside() {
    graph_outside("impact", "alpha", project(), &[false, true]);
}

#[test]
fn callers_outside() {
    graph_outside("callers", "alpha", project(), &[false]);
}
