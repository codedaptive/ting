// codechi:test zut
use super::use_leaves::use_leaves;

#[test]
fn leaves_and_aliases_are_bound_names_and_paths_are_not() {
    assert_eq!(use_leaves("crate::util::take as consume"), ["take", "consume"]);
    assert_eq!(use_leaves("crate::{util::{take as selected}, a::{b, c}}"), ["take", "selected", "b", "c"]);
    assert_eq!(use_leaves("super::*"), Vec::<String>::new());
}

#[test]
fn a_self_import_binds_its_module() {
    assert_eq!(use_leaves("std::io::{self, Read}"), ["Read", "io"]);
}
