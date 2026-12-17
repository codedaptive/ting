// codechi:test rit
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::symbol;
use ::search::search::rank::SearchResult;

use super::format_search_results::format_search_results;

#[test]
fn each_hit_is_its_name_kind_place_and_signature() {
    let hits = [
        SearchResult {
            node: Node {
                signature: Some("(r: f64) -> f64".into()),
                ..symbol("a", NodeKind::Function, "area", "src/lib.rs", 2)
            },
            score: 9.0,
        },
        SearchResult {
            node: symbol("b", NodeKind::Struct, "Circle", "src/shape.rs", 1),
            score: 3.0,
        },
    ];
    assert_eq!(
        format_search_results(&hits),
        "**Search Results (2 found)**\n\n**area** (function)\nsrc/lib.rs:2\n`(r: f64) -> f64`\n\n**Circle** (struct)\nsrc/shape.rs:1\n"
    );
}
