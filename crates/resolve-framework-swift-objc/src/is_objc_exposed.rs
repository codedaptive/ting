//! Explicit Objective-C exposure, with `@nonobjc` taking precedence.

pub(crate) fn is_objc_exposed(window: &str) -> bool {
    !has_attribute(window, "@nonobjc") && has_attribute(window, "@objc")
}

fn has_attribute(window: &str, attribute: &str) -> bool {
    window.match_indices(attribute).any(|(start, _)| {
        // JavaScript's word boundary treats only ASCII letters, digits and underscore as word characters.
        window[start + attribute.len()..]
            .chars()
            .next()
            .is_none_or(|next| !next.is_ascii_alphanumeric() && next != '_')
    })
}
