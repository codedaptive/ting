//! `SynthesisMarks`: the store questions a sync's synthesis check asks.

use ::store::StoreError;

/// The two store questions a sync's synthesis check asks: whether one file opens synthesis (`opens`, with the
/// file's new content, `None` for a removal or a reopen), and the write that marks it due (`mark`, which sets
/// `SYNTHESIS_PENDING_KEY` to `"1"`). A trait so the check's call sites can be unit-tested with a fake.
pub trait SynthesisMarks {
    fn opens(&self, path: &str, content: Option<&str>) -> Result<bool, StoreError>;
    fn mark(&self) -> Result<(), StoreError>;
}
