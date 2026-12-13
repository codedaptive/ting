//! `SwiftCall`: how a Swift call is written at its site.

use crate::swift_call_kind::SwiftCallKind;

/// How a Swift call is written (fork `SwiftCallShape`). The extractor keeps one receiver level, so `super.init(…)`,
/// `axis.entries.removeAll()` and `min(a, b)` all arrive as bare names; the site says which they are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwiftCall {
    /// Bare (implicit self, or a free function), through `self.` / `super.`, or chained on another receiver.
    pub kind: SwiftCallKind,
    /// A chained call's receiver, calls and subscripts dropped (`axis.entries`); empty otherwise.
    pub receiver: String,
    /// A chained call's first argument label, if any (`jpeg` in `contains(jpeg: 0xC2)`).
    pub label: String,
    /// `name[…]`: a subscript of a value, not a call.
    pub subscript: bool,
    /// `URLEncodedFormDecoder().decode(…)`: the type the link before the call constructs.
    pub constructed: Option<String>,
}
