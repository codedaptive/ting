//! Signal backend for owned teardown. ClaimSuccess leaves the real child alive to exercise failed exit proof.
#[derive(Clone, Copy, Default)]
pub enum GuardSignal {
    #[default]
    Kill,
    ClaimSuccess,
}
