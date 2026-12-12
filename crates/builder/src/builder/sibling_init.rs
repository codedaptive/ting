use super::InitAnswer;

pub(super) enum SiblingInit {
    NoSource,
    Seeded(InitAnswer),
    SeedFailed,
}
