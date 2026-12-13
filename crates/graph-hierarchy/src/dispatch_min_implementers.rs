//! `DISPATCH_MIN_IMPLEMENTERS`: when a call through a type counts as runtime dispatch.

/// Direct implementations at or above which a call through the type cannot be resolved to one target statically:
/// the threshold explore uses before it announces an interface-dispatch boundary.
pub const DISPATCH_MIN_IMPLEMENTERS: usize = 8;
