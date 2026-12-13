//! `SwiftCallKind`: the four ways a Swift call is written.

/// The four ways a Swift call is written (fork `SwiftCallShape.shape`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwiftCallKind {
    /// No receiver: implicit `self`, or a free function.
    Bare,
    /// Through `self.` or `Self.`.
    OnSelf,
    /// Through `super.`.
    OnSuper,
    /// On some other receiver.
    Chained,
}
