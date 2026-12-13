use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("through_the_source_tree_a_build_folder_mirrors", || {
        let p = pnpm(
            json!({"main": "./dist/node/index.js", "types": "./dist/node/index.d.ts"}),
            &[(
                "packages/core/src/node/index.ts",
                "export function coreFn(): number { return 3; }\n",
            )],
        );
        lands_on(&p, "apps/web/main.ts", "packages/core/src/node/index.ts");
        assert_eq!(
            p.call("apps/web/main.ts", "run", "coreFn").as_deref(),
            Some("coreFn@packages/core/src/node/index.ts")
        );
    }),
    ("through_exports_first_then_the_roots_main_style_fields", || {
        let first = pnpm(
            json!({"exports": {".": "./dist/index.mjs"}, "main": "./index.js"}),
            &[(
                "packages/core/index.js",
                "module.exports = require('./dist/index.cjs');\n",
            )],
        );
        lands_on(&first, "apps/web/main.ts", "packages/core/src/index.ts");
        let then = pnpm(
            json!({"exports": {".": "./dist/acme-core.mjs"}, "source": "./src/main.ts"}),
            &[(
                "packages/core/src/main.ts",
                "export function coreFn(): number { return 4; }\n",
            )],
        );
        lands_on(&then, "apps/web/main.ts", "packages/core/src/main.ts");
    }),
    ("build_output_with_no_clear_source_links_nothing_new", || {
        let p = pnpm(json!({"main": "./dist/bundle.js"}), &[]);
        assert_eq!(p.import("apps/web/main.ts", "@acme/core"), None);
    }),
    ("a_same_named_private_function_does_not_take_the_packages_callers", || {
        let p = Project::new()
            .json("package.json", json!({"name": "repro", "private": true}))
            .disk("pnpm-workspace.yaml", "packages:\n  - \"packages/*\"\n  - \"apps/*\"\n")
            .json("packages/core/package.json", json!({"name": "@acme/core", "type": "module", "main": "./src/index.ts", "exports": {".": "./src/index.ts"}}))
            .src("packages/core/src/index.ts", "export * from './status.js';\n")
            .src("packages/core/src/status.ts", "export function caseStatus(input: { open: boolean }): string {\n  return 'x';\n}\n")
            .json("apps/web/package.json", json!({"name": "@acme/web", "type": "module"}))
            .src("apps/web/lib/list.ts", "import { caseStatus } from '@acme/core';\nexport const listCases = (cases: unknown[]) => caseStatus(cases);\n")
            .json("apps/worker/package.json", json!({"name": "@acme/worker", "type": "module"}))
            .src("apps/worker/src/interpret.ts", "function caseStatus(raw: string): string { return raw.trim(); }\nexport const interpret = (raw: string) => caseStatus(raw);\n");
        assert_eq!(
            p.call("apps/web/lib/list.ts", "listCases", "caseStatus")
                .as_deref(),
            Some("caseStatus@packages/core/src/status.ts")
        );
    }),
    ("a_file_or_link_dependency_without_root_workspaces_is_imported_by_name", || {
        for spec in ["file:../common", "link:../common"] {
            let p = file_dep(spec);
            assert_eq!(
                p.import("packages/api/src/handler.ts", "acme-shared/utils")
                    .as_deref(),
                Some("file packages/common/utils.ts"),
                "{spec}"
            );
            assert_eq!(
                p.call(
                    "packages/api/src/handler.ts",
                    "handleRequest",
                    "formatLabel"
                )
                .as_deref(),
                Some("formatLabel@packages/common/utils.ts")
            );
            assert_eq!(
                p.call("packages/api/src/handler.ts", "handleRequest", "isAdmin")
                    .as_deref(),
                Some("isAdmin@packages/common/utils.ts")
            );
        }
    }),
    ("a_dependency_the_root_manifest_declares_counts_for_every_file", || {
        let p = Project::new()
            .json(
                "package.json",
                json!({"name": "app", "dependencies": {"@acme/native": "link:./modules/native"}}),
            )
            .json(
                "modules/native/package.json",
                json!({"name": "@acme/native", "main": "./src/index.ts"}),
            )
            .src(
                "modules/native/src/index.ts",
                "export function share(text: string): string { return text; }\n",
            )
            .src(
                "src/screens/Share.ts",
                "import { share } from '@acme/native';\nexport const onShare = () => share('hi');\n",
            );
        assert_eq!(
            p.call("src/screens/Share.ts", "onShare", "share")
                .as_deref(),
            Some("share@modules/native/src/index.ts")
        );
    }),
    ("a_file_dependency_counts_only_under_the_manifest_that_declares_it", || {
        let p = Project::new()
            .json("package.json", json!({"name": "app", "dependencies": {"left-pad": "^1.3.0"}}))
            .src("src/pad.ts", "import leftPad from 'left-pad';\nexport const pad = (s: string) => leftPad(s, 4);\n")
            .json("test/fixture/package.json", json!({"name": "fixture", "dependencies": {"left-pad": "file:../stub-left-pad"}}))
            .src("test/fixture/use.ts", "import leftPad from 'left-pad';\nexport const use = () => leftPad('x', 2);\n")
            .json("test/stub-left-pad/package.json", json!({"name": "left-pad", "main": "index.ts"}))
            .src("test/stub-left-pad/index.ts", "export default function leftPad(s: string, n: number): string { return s.padStart(n); }\n");
        assert_eq!(
            p.import("test/fixture/use.ts", "leftPad").as_deref(),
            Some("file test/stub-left-pad/index.ts")
        );
        // The import strategy alone: name matching must not take the stub either (the next feature's gate).
        assert_eq!(p.import_only("src/pad.ts", "leftPad"), None);
    }),
    ("a_file_dependency_reads_the_targets_own_exports", || {
        let p = Project::new()
            .json("packages/common/package.json", json!({"name": "acme-shared", "exports": {"./utils": "./src/utils.ts"}}))
            .src("packages/common/src/utils.ts", "export function formatLabel(name: string): string { return name; }\n")
            .json("packages/api/package.json", json!({"name": "acme-api", "dependencies": {"acme-shared": "file:../common"}}))
            .src("packages/api/handler.ts", "import { formatLabel } from 'acme-shared/utils';\nexport const h = (n: string) => formatLabel(n);\n");
        assert_eq!(
            p.call("packages/api/handler.ts", "h", "formatLabel")
                .as_deref(),
            Some("formatLabel@packages/common/src/utils.ts")
        );
    }),
];
