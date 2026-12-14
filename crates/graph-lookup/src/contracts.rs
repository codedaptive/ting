//! Lookups on one Send function in a file flagged as generated.
use crate::SymbolLookupHost;

/// Exercise the exact index, search limits and generated-file rules together.
pub fn host(host: &dyn SymbolLookupHost) {
    assert_eq!(host.nodes_by_name("Send")[0].id, "send");
    assert!(host.nodes_by_name("send").is_empty());
    assert!(host.nodes_by_name("missing").is_empty());
    assert_eq!(host.search_nodes("Send", 1)[0].id, "send");
    assert!(host.search_nodes("Send", 0).is_empty());
    let generated = host.generated_file_predicate(&["src/send.go".into(), "src/send.go".into()]);
    assert!(generated("src/send.go"));
    assert!(generated("api/send.pb.go"));
    assert!(!generated("other.go"));
    assert!(!host.generated_file_predicate(&[])("src/send.go"));
}
