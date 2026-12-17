// codechi:test zut
//! `is_c_header_file`: the fork's `HEADER_FILE` (c-macro-renames.ts:37), case-insensitive.

use super::is_c_header_file::is_c_header_file;

#[test]
fn zut_header_extensions_in_any_case() {
    for path in ["a.h", "dir/a.hh", "a.HPP", "a.hxx"] {
        assert!(is_c_header_file(path), "{path}");
    }
}

#[test]
fn zut_sources_and_other_files_are_not_headers() {
    for path in ["a.c", "a.cpp", "a.h.in", "h", "dir.h/a"] {
        assert!(!is_c_header_file(path), "{path}");
    }
}
