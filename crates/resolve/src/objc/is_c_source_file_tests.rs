// codechi:test zut
use super::is_c_source_file::is_c_source_file;

#[test]
fn zut_accepts_each_c_family_source_extension() {
    for path in ["x.c", "x.cc", "x.cpp", "x.cxx", "x.c++", "x.m", "x.mm"] {
        assert!(is_c_source_file(path), "{path}");
    }
}

#[test]
fn zut_accepts_uppercase_and_mixed_case_extensions() {
    for path in ["x.MM", "x.C", "x.Cpp"] {
        assert!(is_c_source_file(path), "{path}");
    }
}

#[test]
fn zut_rejects_headers_and_other_languages() {
    for path in ["x.h", "x.hpp", "x.swift", "x.mm.h"] {
        assert!(!is_c_source_file(path), "{path}");
    }
}

#[test]
fn zut_rejects_a_path_without_a_dot() {
    assert!(!is_c_source_file("Makefile"));
}

#[test]
fn zut_rejects_a_dot_only_in_a_directory() {
    assert!(!is_c_source_file("dir.m/file"));
}

#[test]
fn zut_rejects_an_empty_extension() {
    assert!(!is_c_source_file("x."));
}

#[test]
fn zut_accepts_a_source_file_in_nested_folders() {
    assert!(is_c_source_file("src/a/b.m"));
}
