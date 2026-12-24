use super::{graph_identity, GraphIdentityFields};

#[test]
fn root_has_an_empty_parent_field_and_lengths_count_utf8_bytes() {
    let fields = GraphIdentityFields {
        store_format: 15,
        extraction_version: 28,
        repository: "é".into(),
        commit: "c".into(),
        scope_digest: "s".into(),
        parent: None,
        outside_inputs_digest: "o".into(),
    };
    assert_eq!(
        graph_identity(&fields),
        "d3c8333f1cca498817c5419fa68b1f85ae767b0c4327b83a3dedf3a04b1cc1e9"
    );
}
