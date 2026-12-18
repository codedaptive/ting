use ::index::IndexResult;

pub(super) enum ExplicitBuild {
    Built(IndexResult),
    AlreadyInitialized,
    Seeded,
}
