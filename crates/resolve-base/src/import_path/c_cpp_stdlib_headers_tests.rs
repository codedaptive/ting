// codechi:test zut
//! `C_CPP_STDLIB_HEADERS`: the fork's set (import-resolver.ts:1218-1249).

use std::collections::HashSet;

use super::c_cpp_stdlib_headers::C_CPP_STDLIB_HEADERS;

#[test]
fn the_list_holds_the_forks_139_names_each_once() {
    let names: HashSet<&str> = C_CPP_STDLIB_HEADERS.iter().copied().collect();
    assert_eq!(C_CPP_STDLIB_HEADERS.len(), 139);
    assert_eq!(names.len(), 139);
}

#[test]
fn each_group_is_present_and_delimiters_are_not() {
    for name in ["assert.h", "wctype.h", "cassert", "cwctype", "algorithm", "version"] {
        assert!(C_CPP_STDLIB_HEADERS.contains(&name), "{name}");
    }
    assert!(C_CPP_STDLIB_HEADERS.iter().all(|h| !h.contains(['<', '>', '"'])));
}
