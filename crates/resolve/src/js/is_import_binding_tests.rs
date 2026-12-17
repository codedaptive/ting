// codechi:test rit
//! Receivers whose root the calling file imports.

use super::is_import_binding::is_import_binding;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

fn binding(receiver: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "CameraView.js",
        "import CameraManager from './ExpoCameraManager';\nimport { a as b } from './x';\nCameraManager.go();\n",
    );
    let r = uref("c", &format!("{receiver}.go"), EdgeKind::Calls.into(), "CameraView.js", Language::Javascript, 3);
    is_import_binding(receiver, &r, &ctx, &JsImportResolver::new())
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_receiver_rooted_in_an_imported_local_name_is_an_import_binding() {
        // name-matcher.ts:25624-25627: the receiver's first segment against the file's local import names.
        assert!(binding("CameraManager"));
        assert!(binding("CameraManager.native"));
        assert!(binding("b"));
    }

    #[test]
    fn zit_an_exported_name_under_an_alias_and_an_unimported_name_are_not() {
        assert!(!binding("a"));
        assert!(!binding("cameraManager"));
        assert!(!binding("view.CameraManager"));
    }
}
