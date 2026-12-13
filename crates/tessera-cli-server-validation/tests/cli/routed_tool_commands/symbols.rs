use super::*;

pub(super) fn node_file_symbols_only_case(case: &str) {
    let _slot = process_slot(false);
    let project = if case == "over_limit" {
        let source: String = (0..252).map(|n| format!("pub fn f{n}() {{}}\n")).collect();
        let nodes: Vec<_> = (0..252).map(|n| {
            let name = format!("f{n}");
            symbol(&name, NodeKind::Function, &name, "inside/a.rs", n + 1)
        }).collect();
        let project = TestProject::with_rows("routed-node-many", &nodes, &[],
            &[indexed_file("inside/a.rs", Language::Rust, &source)], true);
        write_sources(&project, &[("inside/a.rs", &source)]);
        settle_index(project.root());
        project
    } else {
        fixture()
    };
    let cli_args = ["node", "-f", "inside/a.rs", "--symbols-only"];
    let server = Server::outside_root();
    assert_server_running(&server, project.root(), false);
    let start = started(&server, project.root(), project.root(), &cli_args);
    assert_eq!(start.status.code(), Some(0), "{}", String::from_utf8_lossy(&start.stderr));
    assert_server_running(&server, project.root(), true);
    let args = serde_json::json!({"file": "inside/a.rs", "symbolsOnly": true});
    let result = ::tool_node::handlers::node::handle_node(&project.open(), args.as_object().unwrap(), None);
    assert!(!result.is_error, "{result:?}");
    let output = server.command(project.root()).args(cli_args).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text, format!("{}\n", result.content[0].text));
    if case == "over_limit" {
        assert!(text.contains("+52 more"), "{text}");
    }
}
