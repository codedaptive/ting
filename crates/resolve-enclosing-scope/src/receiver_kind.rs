//! `ReceiverKind`: what a call recorded by its bare name is written on.

/// What a call is written on: bare (`render()`), the instance (`this.`, `self.`, Python's `cls.`), or `super`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReceiverKind {
    Bare,
    This,
    Super,
}
