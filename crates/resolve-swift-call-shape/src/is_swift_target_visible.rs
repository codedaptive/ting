//! `is_swift_target_visible`: can a Swift file's declarations be seen from another file, as far as test targets go?

/// Whether a Swift file's declarations are visible from another file as far as separate modules go (fork
/// `isSwiftTargetVisible`): one under a `…Tests` directory (SwiftPM's `Tests/VaporTests`, Xcode's `KingfisherTests`)
/// or in a playground only from inside it. A test target imports the module it tests, never the reverse.
pub(crate) fn is_swift_target_visible(decl_file: &str, from_file: &str) -> bool {
    let segments: Vec<&str> = decl_file.split('/').collect();
    let dirs = &segments[..segments.len().saturating_sub(1)];
    let Some(target) = dirs
        .iter()
        .position(|seg| seg.ends_with("Tests") || seg.ends_with(".playground"))
    else {
        return true;
    };
    let prefix = format!("{}/", dirs[..=target].join("/"));
    from_file.starts_with(&prefix)
}
