//! `GoMethodNames`: a Go type's method set as go-implements matches it (fork 4fdda779,
//! callback-synthesizer.ts:903-913 and :1242-1271, `GoMethodNames`, `methodNames`, `covers` and `coversOpaque`).

use std::collections::HashSet;

/// The methods a type has by `go_method_key` (its own, those its embedded types bring and those a standard-library
/// embedding brings), and the outside types it embeds whose methods nothing names, each as `GoTypes::outside` keys
/// them. `composite` is false when `methods` is the type's own set alone: it embeds nothing and nothing from outside.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct GoMethodNames {
    pub(crate) methods: HashSet<String>,
    pub(crate) opaque: HashSet<String>,
    pub(crate) composite: bool,
}
