//! `HOST_GLOBAL_PREFIXES`: the prefixes of a path hung on the global object.

/// A path on the global object, `window.` or `globalThis.` (fork `HOST_GLOBAL_PREFIX`, name-matcher.ts:15643).
/// `self.` is not one: in page code `self` is far more often `var self = this`.
pub const HOST_GLOBAL_PREFIXES: [&str; 2] = ["window.", "globalThis."];
