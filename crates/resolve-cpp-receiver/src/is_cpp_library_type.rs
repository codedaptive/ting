//! `is_cpp_library_type`: whether a C++ declared type is the standard library's.

/// Whether the normalized declared type `written` (`std::string`, `::std::vector`) is a standard-library type, which
/// declares no project method: its first segment, after an optional leading `::`, is `std`, and its last starts with
/// a lowercase ASCII letter (fork `isCppLibraryType` and `cppWrittenTypeIsLibrary`, name-matcher.ts:18170-18220).
/// The fork's other library rules (abseil and other namespaces the project declares nothing in, `_t` names, members
/// of a specialization, a project type spelled the same in `std`) are not applied.
pub(crate) fn is_cpp_library_type(written: &str) -> bool {
    let mut segments = written.strip_prefix("::").unwrap_or(written).split("::");
    segments.next() == Some("std")
        && segments
            .last()
            .is_some_and(|name| name.starts_with(|c: char| c.is_ascii_lowercase()))
}
