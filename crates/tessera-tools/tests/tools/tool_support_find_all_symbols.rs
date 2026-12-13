use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::graph_project;
use ::tool_support::handlers::test_graph::symbol;

use ::tool_support::handlers::symbols::find_all_symbols::find_all_symbols;

fn ids(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|n| n.id.as_str()).collect()
}

fn rit_one_exact_match_has_no_note() {
    let project = graph_project(
        "all-one",
        &[symbol("a", NodeKind::Function, "render", "src/a.rs", 3)],
        &[],
    );
    let found = find_all_symbols(&project.open(), "render");
    assert_eq!(ids(&found.nodes), ["a"]);
    assert_eq!(found.note, "");
}

fn rit_several_matches_put_keepers_first_and_list_each_in_the_note() {
    let nodes = [
        symbol("g", NodeKind::Function, "Send", "api/rpc.pb.go", 7),
        symbol("k", NodeKind::Method, "Send", "src/send.go", 12),
    ];
    let project = graph_project("all-many", &nodes, &[]);
    let found = find_all_symbols(&project.open(), "Send");
    assert_eq!(ids(&found.nodes), ["k", "g"]);
    assert_eq!(
        found.note,
        "\n\n> **Note:** Aggregated results across 2 symbols named \"Send\": method at src/send.go:12, function at api/rpc.pb.go:7"
    );
}

fn rit_a_missing_name_is_no_match_with_the_near_names_suggested() {
    let nodes = [
        symbol("a", NodeKind::Function, "renderPage", "src/a.rs", 3),
        symbol("b", NodeKind::Function, "renderPanel", "src/b.rs", 3),
    ];
    let project = graph_project("all-missing", &nodes, &[]);
    let found = find_all_symbols(&project.open(), "render");
    assert!(found.nodes.is_empty());
    assert!(
        found
            .note
            .starts_with("\n\n> **Note:** no symbol named \"render\". Did you mean: "),
        "{}",
        found.note
    );
    assert!(
        found.note.contains("renderPage")
            && found.note.contains("renderPanel")
            && found.note.ends_with('?')
    );
    let nothing = find_all_symbols(&project.open(), "zzzqqq");
    assert_eq!(nothing.note, "");
}

fn rit_a_qualified_name_matches_its_owner_only() {
    let nodes = [
        Node {
            qualified_name: "Store::insert".into(),
            ..symbol("a", NodeKind::Method, "insert", "src/store.rs", 4)
        },
        Node {
            qualified_name: "Cache::insert".into(),
            ..symbol("b", NodeKind::Method, "insert", "src/cache.rs", 4)
        },
    ];
    let project = graph_project("all-qualified", &nodes, &[]);
    assert_eq!(
        ids(&find_all_symbols(&project.open(), "Store::insert").nodes),
        ["a"]
    );
}

fn rit_a_nix_option_path_resolves_to_its_declaration_and_writes() {
    let nix = |id: &str, name: &str| Node {
        language: Language::Nix,
        ..symbol(id, NodeKind::Variable, name, "home.nix", 1)
    };
    let nodes = [
        nix("d", "options.xdg.configFile"),
        nix("w", "xdg.configFile.\"git/config\".text"),
    ];
    let project = graph_project("all-nix", &nodes, &[]);
    let found = find_all_symbols(&project.open(), "xdg.configFile");
    assert_eq!(ids(&found.nodes), ["d", "w"]);
    assert_eq!(found.note, "");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_one_exact_match_has_no_note,
        rit_several_matches_put_keepers_first_and_list_each_in_the_note,
        rit_a_missing_name_is_no_match_with_the_near_names_suggested,
        rit_a_qualified_name_matches_its_owner_only,
        rit_a_nix_option_path_resolves_to_its_declaration_and_writes,
    );
}
