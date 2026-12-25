// codechi:test zut
use super::moved_branch_parent::{moved_branch_parent, MovedBranchParent};

#[test]
fn moved_branch_parent_is_the_parent_graph_at_the_merge_base() {
    #[rustfmt::skip]
    let rows: [(&str, Option<&str>, Option<&str>, MovedBranchParent); 5] = [
        ("parent unmoved", Some("m1"), None, MovedBranchParent::Use("id-m1".into())),
        ("parent unmoved, published again under another identity", Some("m1"), Some("id-m1-again"),
            MovedBranchParent::Use("id-m1".into())),
        ("parent moved and published at the merge base", Some("m2"), Some("id-m2"), MovedBranchParent::Use("id-m2".into())),
        ("parent moved and not published", Some("m2"), None, MovedBranchParent::WaitForParent),
        ("no merge base", None, None, MovedBranchParent::NoMergeBase),
    ];
    for (row, merge_base, published, expected) in rows {
        assert_eq!(moved_branch_parent("id-m1", "m1", merge_base, published), expected, "{row}");
    }
}
