// codechi:test zut
//! Python's standard-library method names.

use super::python_std_method_name::python_std_method_name;

#[test]
fn zut_dict_list_str_file_and_re_methods_are_std_names() {
    // name-matcher.ts:6733-6738: one from each line of the fork's list.
    for name in ["setdefault", "append", "union", "replace", "rfind", "flush", "fullmatch"] {
        assert!(python_std_method_name(name), "{name}");
    }
}

#[test]
fn zut_project_method_names_are_not() {
    for name in ["to_wire", "flush_all", "execute", "delete", "sorted", "unwrap"] {
        assert!(!python_std_method_name(name), "{name}");
    }
}
