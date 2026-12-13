//! `Memo`: the keyed cache the per-language memos on the resolver are built from (`SwiftMemo`, `RustMemo`).

mod memo;
mod memo_get;
mod memo_put;
pub use memo::Memo;
