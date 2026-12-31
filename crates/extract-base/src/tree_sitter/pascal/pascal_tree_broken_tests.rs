// codechi:test zit
use super::pascal_probe_tests_support::{find, with_broken_pascal, with_pascal};

// tree-sitter.ts:9916: the root's `hasError`, asked from any node of the tree.
#[test]
fn reads_the_roots_error_flag_from_any_node() {
    assert!(!with_pascal("program P;\nbegin\n  Work;\nend.", |ctx, root| ctx.pascal_tree_broken(find(root, "identifier", 1))));
    let broken = "program P;\nbegin\n  Work;\n  X := ) ;\nend.";
    assert!(with_broken_pascal(broken, |ctx, root| ctx.pascal_tree_broken(find(root, "identifier", 0))));
}

// The answer is kept for the file once read.
#[test]
fn the_first_answer_is_kept() {
    let kept = with_pascal("program P;\nbegin\nend.", |ctx, root| {
        ctx.pascal.tree_broken = Some(true);
        ctx.pascal_tree_broken(root)
    });
    assert!(kept);
}
