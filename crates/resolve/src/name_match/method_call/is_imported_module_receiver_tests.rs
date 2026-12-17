// codechi:test rit
//! Receivers that are an imported module or an outside package's binding.

use super::is_imported_module_receiver::is_imported_module_receiver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

fn context() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"dependencies":{"lodash":"4.0.0"}}"#);
    ctx.add_file(
        "src/app.js",
        "import * as util from './util';\nimport merge from 'lodash';\nimport Store from './store';\n",
    );
    ctx.add_file("src/util.js", "export function a() {}\n");
    ctx.add_file("src/store.js", "export default class Store {}\n");
    ctx
}

fn module_receiver(ctx: &MemoryContext, receiver: &str) -> bool {
    let r = uref("c", &format!("{receiver}.go"), EdgeKind::Calls.into(), "src/app.js", Language::Javascript, 4);
    is_imported_module_receiver(receiver, &r, ctx, &JsImportResolver::new())
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_namespace_import_is_a_module_receiver_through_its_root() {
        // name-matcher.ts:25554-25557: the root's binding is a namespace import.
        let ctx = context();
        assert!(module_receiver(&ctx, "util"));
        assert!(module_receiver(&ctx, "util.inner"));
    }

    #[test]
    fn zit_a_declared_outside_package_binding_is_a_module_receiver() {
        // name-matcher.ts:25557: `isOutOfRepoImport` of the binding's source.
        assert!(module_receiver(&context(), "merge"));
    }

    #[test]
    fn zit_a_project_default_import_and_an_unimported_name_are_not() {
        let ctx = context();
        assert!(!module_receiver(&ctx, "Store"));
        assert!(!module_receiver(&ctx, "store"));
        assert!(!module_receiver(&ctx, "other.util"));
    }
}
