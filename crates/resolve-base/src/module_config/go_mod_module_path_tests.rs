// codechi:test zut
use super::go_mod_module_path;

#[test]
fn directive_ignores_comments_and_strips_quotes() {
    // Fork go-module.ts:32-49.
    assert_eq!(go_mod_module_path("// module ignored\nmodule \"github.com/go-chi/chi/v5\" // comment\n"), Some("github.com/go-chi/chi/v5".into()));
    assert_eq!(go_mod_module_path("module 'example.com/app'\n"), Some("example.com/app".into()));
}

#[test]
fn absent_or_empty_module_has_no_path() {
    // Fork go-module.ts:40-49.
    assert_eq!(go_mod_module_path("// module example.com/fake\nrequire x v1\n"), None);
    assert_eq!(go_mod_module_path("module \"\"\n"), None);
}
