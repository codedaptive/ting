use super::DefaultIgnore;

/// Match only the built-in exclusions.
pub fn defaults_only_ignore() -> DefaultIgnore {
    DefaultIgnore::from_patterns(&[])
}
