#[derive(Debug, PartialEq, Eq)]
pub(super) enum MovedBranchParent {
    Use(String),
    WaitForParent,
    NoMergeBase,
}

pub(super) fn moved_branch_parent(
    recorded_identity: &str,
    recorded_commit: &str,
    merge_base: Option<&str>,
    published_at_base: Option<&str>,
) -> MovedBranchParent {
    match (merge_base, published_at_base) {
        (None, _) => MovedBranchParent::NoMergeBase,
        (Some(base), _) if base == recorded_commit => MovedBranchParent::Use(recorded_identity.to_owned()),
        (Some(_), Some(identity)) => MovedBranchParent::Use(identity.to_owned()),
        (Some(_), None) => MovedBranchParent::WaitForParent,
    }
}
