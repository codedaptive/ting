//! Value-container modes from f2b04c92 function-ref.ts.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureMode {
    Args,
    Rhs,
    Value,
    List,
    Varinit,
}
