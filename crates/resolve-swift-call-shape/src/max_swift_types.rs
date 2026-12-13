//! `MAX_SWIFT_TYPES`: how many types a Swift hierarchy walk visits.

/// The most types a walk visits (the fork's bound): deep enough for any real hierarchy, and a stop for a cyclic one.
pub(crate) const MAX_SWIFT_TYPES: usize = 40;
