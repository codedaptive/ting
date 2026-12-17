use ::shared_model::FileRecord;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::graph_lookup::SymbolLookupHost;

use ::tool_support_project::test_project::{file_record, node, TestProject};

fn function(id: &str, name: &str, path: &str) -> Node {
    Node {
        name: name.into(),
        qualified_name: name.into(),
        ..node(id, NodeKind::Function, path, Language::Go)
    }
}

fn rit_names_search_and_generated_files_come_from_the_index() {
    let nodes = [
        function("a", "Send", "api/rpc.pb.go"),
        function("b", "Send", "src/send.go"),
    ];
    let files: Vec<FileRecord> = vec![
        file_record("api/rpc.pb.go", Language::Go, 1),
        FileRecord {
            generated: Some(true),
            ..file_record("src/send.go", Language::Go, 1)
        },
    ];
    let project = TestProject::with_rows("lookup-host", &nodes, &[], &files, true);
    let opened = project.open();
    let host = graph_lookup::ProjectLookup(&opened);
    let by_name: Vec<String> = host
        .nodes_by_name("Send")
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(by_name, ["a", "b"]);
    assert_eq!(host.search_nodes("Send", 1).len(), 1);
    let paths = ["src/send.go".to_string()];
    let is_generated = host.generated_file_predicate(&paths);
    assert!(is_generated("src/send.go"));
    assert!(is_generated("api/rpc.pb.go"));
    assert!(!is_generated("src/other.go"));
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_names_search_and_generated_files_come_from_the_index,
    );
}
