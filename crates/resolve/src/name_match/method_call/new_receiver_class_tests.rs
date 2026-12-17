// codechi:test rit
mod integration {
    use super::super::new_receiver_class::new_receiver_class;
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::import_resolver::JsImportResolver;
    use ::resolve_base::test_support::{node, uref};
    use ::resolve_base::types::UnresolvedRef;
    use ::shared::{EdgeKind, Language, NodeKind};

    fn fixture(source: &str, name: &str) -> (MemoryContext, UnresolvedRef) {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/app.js", source);
        let r = uref("caller", name, EdgeKind::Calls.into(), "src/app.js", Language::Javascript, 2);
        (ctx, r)
    }

    // Fork name-matcher.ts:31174-31181,31189: a dotted written class uses its last segment.
    #[test]
    fn zit_new_receiver_class_namespace_member() {
        let (ctx, r) = fixture("import * as m from './m';\n", "new m.Logger().info");
        assert_eq!(new_receiver_class(&r, &ctx, &JsImportResolver::new()), Some("Logger".into()));
    }

    // Fork name-matcher.ts:31179-31183: a named import alias uses the exported name.
    #[test]
    fn zit_new_receiver_class_named_import_alias() {
        let (ctx, r) = fixture("import { Logger as L } from './m';\n", "new L().info");
        assert_eq!(new_receiver_class(&r, &ctx, &JsImportResolver::new()), Some("Logger".into()));
    }

    // Fork name-matcher.ts:31179-31183,31189: a default import keeps its written name.
    #[test]
    fn zit_new_receiver_class_default_import() {
        let (ctx, r) = fixture("import L from './m';\n", "new L().info");
        assert_eq!(new_receiver_class(&r, &ctx, &JsImportResolver::new()), Some("L".into()));
    }

    // Fork name-matcher.ts:31185-31187: an unshadowed built-in is not a project class.
    #[test]
    fn zit_new_receiver_class_unshadowed_builtin() {
        let (ctx, r) = fixture("new Map().get();\n", "new Map().get");
        assert_eq!(new_receiver_class(&r, &ctx, &JsImportResolver::new()), None);
    }

    // Fork name-matcher.ts:31185-31189: a class declared in the caller's file shadows the built-in.
    #[test]
    fn zit_new_receiver_class_locally_declared_builtin() {
        let (mut ctx, r) = fixture("class Map {}\nnew Map().get();\n", "new Map().get");
        ctx.add_node(node("map", NodeKind::Class, "Map", "Map", "src/app.js", Language::Javascript, 1));
        assert_eq!(new_receiver_class(&r, &ctx, &JsImportResolver::new()), Some("Map".into()));
    }

    // Fork name-matcher.ts:31179-31185: an imported built-in name is retained.
    #[test]
    fn zit_new_receiver_class_imported_builtin() {
        let (ctx, r) = fixture("import { Map } from './m';\n", "new Map().get");
        assert_eq!(new_receiver_class(&r, &ctx, &JsImportResolver::new()), Some("Map".into()));
    }

    // Fork name-matcher.ts:31177-31178,31189,31200-31203: the empty last segment is refused by !cls.
    #[test]
    fn zit_new_receiver_class_empty_last_segment() {
        let (ctx, r) = fixture("new a.().m();\n", "new a.().m");
        assert_eq!(new_receiver_class(&r, &ctx, &JsImportResolver::new()), None);
    }
}
