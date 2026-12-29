use ::shared::{Language, NodeKind};
use ::tool_node::handlers::node::handle_file_view;
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::test_project::{file_record, TestProject};
use ::tool_support::project::IndexedProject;

use crate::partial_folder::{head_file_source, init_git, layered_sparse_over};

#[test]
fn zit_layered_sparse_node_file_view_of_left_out_path_comes_from_head() {
    let nodes = [symbol("beta", NodeKind::Function, "beta", "outside/b.rs", 1)];
    let files = [file_record("outside/b.rs", Language::Rust, 1)];
    let base = TestProject::with_rows("layered-node-file-view", &nodes, &[], &files, true);
    init_git(base.root());
    let (base, top) = layered_sparse_over(base);
    assert!(!top.path.join("outside/b.rs").exists());
    let project = IndexedProject::open_overlay(&top.path, &[base.root().to_path_buf()])
        .unwrap()
        .with_file_source(head_file_source(&top.path));
    let result = handle_file_view(&project, "outside/b.rs", None, None, false);
    assert!(!result.is_error, "{:?}", result.content);
    let text = &result.content[0].text;
    assert!(text.contains("**outside/b.rs**"), "{text}");
    assert!(text.contains("1\tpub fn beta() {}"), "{text}");
}
