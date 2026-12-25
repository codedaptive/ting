use ::store::location::StoreFileVerdict;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UninitTarget {
    NotInitialized,
    Remove,
    RemoveUnjudged,
    Kept(StoreFileVerdict),
}
