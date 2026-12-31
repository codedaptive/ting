// codechi:test zit
use super::{test_context::with_context, test_support::Config};

#[test]
fn zut_context_walk_source_reads_utf8_node_text() {
    with_context("fn café() {}", &Config::default(), |ctx, root| {
        let name = root.named_child(0).unwrap().child_by_field_name("name").unwrap();
        assert_eq!(ctx.walk_source().node_text(name), "café");
    });
}
