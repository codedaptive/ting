//! Re-export chains: a barrel passes a symbol on and the importer reaches its declaration.

use serde_json::json;

use crate::support::Project;

pub(crate) const CASES: &[crate::Case] = &[
    ("chases_a_three_hop_barrel_chain_wildcard_then_named_then_declaration", || {
        let p = Project::new()
            .src(
                "src/services/auth.ts",
                "export function signIn(): void {}\n",
            )
            .src(
                "src/services/index.ts",
                "export { signIn } from './auth';\n",
            )
            .src("src/all.ts", "export * from './services/index';\n")
            .src(
                "src/main.ts",
                "import { signIn } from './all';\nexport function go(): void { signIn(); }\n",
            );
        assert_eq!(
            p.call("src/main.ts", "go", "signIn").as_deref(),
            Some("signIn@src/services/auth.ts")
        );
    }),
    ("follows_a_renamed_named_re_export", || {
        let p = Project::new()
            .src("src/auth.ts", "export function signIn(): void {}\n")
            .src(
                "src/index.ts",
                "export { signIn as login } from './auth';\n",
            )
            .src(
                "src/main.ts",
                "import { login } from './index';\nexport function go(): void { login(); }\n",
            );
        assert_eq!(
            p.call("src/main.ts", "go", "login").as_deref(),
            Some("signIn@src/auth.ts")
        );
    }),
    ("follows_a_default_re_export_of_a_svelte_component", || {
        // The alias `Foo` differs from the component's name `RealButton`, so only the import chase can connect them.
        let p = Project::new()
            .src("src/lib/RealButton.svelte", "<script lang=\"ts\">\n  export let label: string = '';\n</script>\n\n<button>{label}</button>\n")
            .src("src/lib/index.ts", "export { default as Foo } from './RealButton.svelte';\n")
            .src("src/Bar.svelte", "<script lang=\"ts\">\n  import { Foo } from './lib';\n</script>\n\n<Foo />\n");
        assert_eq!(
            p.call("src/Bar.svelte", "Bar", "Foo").as_deref(),
            Some("RealButton@src/lib/RealButton.svelte")
        );
    }),
    ("a_bare_directory_import_reaches_its_index_through_the_rename", || {
        let p = Project::new()
            .src("src/util.ts", "export function realHelper(): void {}\n")
            .src(
                "src/index.ts",
                "export { realHelper as helper } from './util';\n",
            )
            .src(
                "src/main.ts",
                "import { helper } from '.';\nexport function go(): void { helper(); }\n",
            )
            .src(
                "src/main2.ts",
                "import { helper } from './';\nexport function go2(): void { helper(); }\n",
            );
        assert_eq!(
            p.call("src/main.ts", "go", "helper").as_deref(),
            Some("realHelper@src/util.ts")
        );
        assert_eq!(
            p.call("src/main2.ts", "go2", "helper").as_deref(),
            Some("realHelper@src/util.ts")
        );
    }),
    ("a_workspace_package_subpath_barrel_reaches_its_component", || {
        // `Thing` differs from the component `Widget`, so only workspace resolution can connect the edge.
        let p = Project::new()
            .json("package.json", json!({"name": "root", "private": true, "workspaces": ["packages/*"]}))
            .json("packages/ui/package.json", json!({"name": "@scope/ui", "version": "1.0.0"}))
            .src("packages/ui/widgets/Widget.svelte", "<script lang=\"ts\">\n  export let label: string = '';\n</script>\n\n<button>{label}</button>\n")
            .src("packages/ui/widgets/index.ts", "export { default as Thing } from './Widget.svelte';\n")
            .src("app/App.svelte", "<script lang=\"ts\">\n  import { Thing } from '@scope/ui/widgets';\n</script>\n\n<Thing />\n");
        assert_eq!(
            p.call("app/App.svelte", "App", "Thing").as_deref(),
            Some("Widget@packages/ui/widgets/Widget.svelte")
        );
    }),
    ("a_cycle_of_barrels_still_reaches_a_declaration_on_another_branch", || {
        let p = Project::new()
            .src("src/a.ts", "export * from './b';\nexport * from './c';\n")
            .src("src/b.ts", "export * from './a';\n")
            .src("src/c.ts", "export function real(): void {}\n")
            .src(
                "src/main.ts",
                "import { real } from './a';\nexport function go(): void { real(); }\n",
            );
        assert_eq!(
            p.call("src/main.ts", "go", "real").as_deref(),
            Some("real@src/c.ts")
        );
    }),
    ("a_cycle_of_barrels_ends", || {
        let p = Project::new()
            .src("src/a.ts", "export * from './b';\n")
            .src("src/b.ts", "export * from './a';\n")
            .src(
                "src/main.ts",
                "import { ghost } from './a';\nexport function go(): void { ghost(); }\n",
            );
        assert_eq!(p.call("src/main.ts", "go", "ghost"), None);
    }),
    ("a_chain_deeper_than_the_limit_is_not_followed", || {
        let mut p = Project::new().src("src/m9.ts", "export function deep(): void {}\n");
        for i in (0..9).rev() {
            p = p.src(
                &format!("src/m{i}.ts"),
                &format!("export * from './m{}';\n", i + 1),
            );
        }
        p = p.src(
            "src/main.ts",
            "import { deep } from './m0';\nexport function go(): void { deep(); }\n",
        );
        // m0 .. m9 is nine re-exports from the importer's module: past REEXPORT_MAX_DEPTH the chase stops.
        assert_eq!(
            p.via_import(
                "src/main.ts",
                "go",
                "deep",
                ::shared_model::EdgeKind::Calls
            )
            .map(|_| ()),
            None
        );
    }),
];
