// codechi:test zut
use super::is_erlang_app_file;

#[test]
fn matches_app_and_app_src_by_full_suffix() {
    assert!(is_erlang_app_file("src/myapp.app.src"));
    assert!(is_erlang_app_file("ebin/myapp.app"));
    assert!(is_erlang_app_file("ebin/MYAPP.APP"));
    assert!(!is_erlang_app_file("legacy/module.src"));
    assert!(!is_erlang_app_file("ebin/myapp.apps"));
}
