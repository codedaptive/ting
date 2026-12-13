//! A call through an imported binding's member: the shapes that link the member, the shapes that must not link the
//! binding (fork `isUnresolvedJsMemberCall`, `CHAIN_SHAPE`), and the edge kind of a static call (#825).

use ::shared_model::EdgeKind;

use crate::support::Project;

pub(crate) const CASES: &[crate::Case] = &[
    ("a_static_call_on_a_named_class_import_is_a_calls_edge_to_the_method", || {
        let p = Project::new()
            .src("src/a.ts", "export class Foo {\n}\n")
            .method("src/a.ts", "Foo", "make", 2)
            .src(
                "src/use.ts",
                "import { Foo } from './a';\nexport function go() { return Foo.make(); }\n",
            );
        // Linked to the class, the call would be promoted to `instantiates` and the method would show no callers.
        assert_eq!(
            p.call("src/use.ts", "go", "Foo.make").as_deref(),
            Some("make@src/a.ts")
        );
        assert_eq!(
            p.call_edges("src/use.ts", "go", "Foo.make"),
            [(EdgeKind::Calls, "make@src/a.ts".to_string())]
        );
        // The class itself, called, is a construction.
        assert_eq!(
            p.call_edges("src/use.ts", "go", "Foo"),
            [(EdgeKind::Instantiates, "Foo@src/a.ts".to_string())]
        );
    }),
    ("a_deep_member_chain_from_an_imported_binding_does_not_link_the_binding", || {
        let p = Project::new()
            .src("src/store.ts", "export const store = { config: { get() {} } };\n")
            .src("src/use.ts", "import { store } from './store';\nexport function go() { return store.config.get(); }\n");
        assert_eq!(p.call("src/use.ts", "go", "store.config.get"), None);
        // One level down is still the binding's member.
        assert_eq!(
            p.call("src/use.ts", "go", "store.get").as_deref(),
            Some("store@src/store.ts")
        );
    }),
    ("a_deep_chain_through_a_namespace_import_links_the_module_member", || {
        let p = Project::new()
            .src("src/lib.ts", "export function number() {}\n")
            .src(
                "src/use.ts",
                "import * as z from './lib';\nexport function go() { return z.number(); }\n",
            );
        assert_eq!(
            p.call("src/use.ts", "go", "z.number").as_deref(),
            Some("number@src/lib.ts")
        );
    }),
    ("a_call_on_a_call_result_never_binds_the_imported_root", || {
        let p = Project::new()
            .src("src/store.ts", "export const useStore = create();\n")
            .src("src/use.ts", "import { useStore } from './store';\nexport function go() { return useStore.getState().reset(); }\n");
        assert_eq!(
            p.call("src/use.ts", "go", "useStore.getState().reset"),
            None
        );
    }),
];
