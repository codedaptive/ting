//! `rust_is_std_wrapper_path`: syntax-only admission of wrapper path roots.

/// Accept an empty path or a first segment of exactly `std`, `alloc` or `core`, without proving declaration identity.
/// This is the root rule of the fork's `rustReadType` (10670) and `rustItemOf` (11240) wrapper patterns.
/// Each reader retains its own wrapper names and spelling restrictions; `rust_path_head` removes a leading `::`,
/// so readers that reject that spelling must check the original text.
pub fn rust_is_std_wrapper_path(path: &[String]) -> bool {
    path.first()
        .is_none_or(|p| matches!(p.as_str(), "std" | "core" | "alloc"))
}
