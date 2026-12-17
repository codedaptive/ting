// codechi:test rit
use super::is_objc_file_local_elsewhere::is_objc_file_local_elsewhere;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn a_source_files_own_c_type_or_global_is_local_to_it() {
    let r = uref(
        "f",
        "X",
        EdgeKind::References.into(),
        "main.m",
        Language::Objc,
        1,
    );
    let local = |kind, file: &str, language| node("1", kind, "X", "X", file, language, 1);
    assert!(is_objc_file_local_elsewhere(
        &local(NodeKind::Variable, "vars.m", Language::Objc),
        &r
    ));
    assert!(is_objc_file_local_elsewhere(
        &local(NodeKind::Struct, "a.mm", Language::Objc),
        &r
    ));
    // A header's, the reference's own file's, a class, or another language's: not.
    assert!(!is_objc_file_local_elsewhere(
        &local(NodeKind::Variable, "vars.h", Language::Objc),
        &r
    ));
    assert!(!is_objc_file_local_elsewhere(
        &local(NodeKind::Variable, "main.m", Language::Objc),
        &r
    ));
    assert!(!is_objc_file_local_elsewhere(
        &local(NodeKind::Class, "vars.m", Language::Objc),
        &r
    ));
    assert!(!is_objc_file_local_elsewhere(
        &local(NodeKind::Variable, "vars.c", Language::C),
        &r
    ));
}
