// codechi:test rit
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::store::location::database_path;
use ::tool_nav::handlers::impact::handle_impact;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;
use serde_json::json;

#[test]
fn rit_nav_rework_a_nix_prefix_read_failure_is_not_a_successful_partial_match() {
    let nodes = [
        Node {
            name: "options.services.web".into(),
            qualified_name: "options.services.web".into(),
            ..node(
                "declaration",
                NodeKind::Variable,
                "options.nix",
                Language::Nix,
            )
        },
        Node {
            name: "services.web.enable".into(),
            qualified_name: "services.web.enable".into(),
            ..node("write", NodeKind::Variable, "config.nix", Language::Nix)
        },
    ];
    let project = TestProject::with_rows("nix-prefix-failure", &nodes, &[], &[], true);
    let opened = project.open();
    let conn = rusqlite::Connection::open(database_path(project.root())).unwrap();
    conn.execute(
        "UPDATE nodes SET kind = 'invalid_kind' WHERE id = 'write'",
        [],
    )
    .unwrap();
    let args = json!({"symbol":"services.web"});
    let result = handle_impact(&opened, args.as_object().unwrap(), None);
    assert!(result.is_error, "{}", result.content[0].text);
    assert!(
        opened.graph().take_error().is_none(),
        "the failing call must consume its error"
    );
    conn.execute("UPDATE nodes SET kind = 'variable' WHERE id = 'write'", [])
        .unwrap();
    let result = handle_impact(&opened, args.as_object().unwrap(), None);
    assert!(!result.is_error, "{}", result.content[0].text);
}
