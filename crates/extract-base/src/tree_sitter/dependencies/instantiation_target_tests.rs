// codechi:test zit
use super::{
    instantiation_target,
    test_support::{find, with_tree},
};
use ::shared::Language;
use crate::tree_sitter::WalkSource;
#[test]
fn go_literals_keep_the_package_path_and_skip_composite_type_literals() {
    // The pinned composite-literal gate accepts named types, not generic_type wrappers.
    let source = "package p\nvar w = pkg.Widget{}\nvar s = []Widget{}";
    with_tree("go", source, |root| {
        let declaration = find(root, "composite_literal");
        assert_eq!(
            instantiation_target(declaration, &WalkSource::utf8(source), Language::Go)
                .unwrap()
                .0,
            "pkg.Widget"
        );
    });
    let source = "package p\nvar s = []Widget{}";
    with_tree("go", source, |root| {
        assert!(
            instantiation_target(find(root, "composite_literal"), &WalkSource::utf8(source), Language::Go).is_none()
        )
    });
}
