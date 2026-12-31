// codechi:test zut
//! `module_tail`.

use super::module_tail;

#[test]
fn a_module_path_is_keyed_by_its_stem_behind_module() {
    assert_eq!(module_tail("./pages/Team"), "module:Team");
    assert_eq!(module_tail("@/views/error/404.vue"), "module:404");
    assert_eq!(module_tail("src/config"), "module:config");
}

#[test]
fn a_path_of_dots_has_no_module_tail() {
    assert_eq!(module_tail(".."), "");
    assert_eq!(module_tail("./"), "");
}
