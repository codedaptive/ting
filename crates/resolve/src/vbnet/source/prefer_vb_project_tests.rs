// codechi:test rit
use super::super::vb_test_support::{reference, vb};
use super::prefer_vb_project;
use ::resolve_base::context::MemoryContext;
use ::shared::{Node, NodeKind};

fn at(id: &str, file: &str) -> Node {
    vb(id, NodeKind::Method, "Run", "Run", file, 1, 1)
}

// Fork vbnet-receivers.ts:934-946: the reference's own file first, the rest in given order (no project root, so no
// project group).
#[test]
fn zut_prefer_vb_project_puts_own_file_first() {
    let ctx = MemoryContext::default();
    let rows: [(Vec<Node>, &[&str]); 2] = [
        (vec![at("b", "B.vb"), at("a1", "A.vb"), at("c", "C.vb"), at("a2", "A.vb")], &["a1", "a2", "b", "c"]),
        (vec![at("b", "B.vb")], &["b"]),
    ];
    for (nodes, want) in rows {
        let got = prefer_vb_project(nodes, &reference("caller", "Run", "A.vb", 1), &ctx);
        assert_eq!(got.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), want);
    }
}
