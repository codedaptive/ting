#[derive(Debug, PartialEq, Eq)]
pub(super) enum ColdStart {
    OwnLayer,
    AlreadyBuilt,
    Build,
}
