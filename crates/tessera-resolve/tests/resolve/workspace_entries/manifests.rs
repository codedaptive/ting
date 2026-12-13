use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("through_main_module_types_and_exports_forms", || {
        for manifest in [
            json!({"main": "./src/index.ts"}),
            json!({"module": "./src/index.ts"}),
            json!({"types": "./src/index.ts"}),
            json!({"exports": "./src/index.ts"}),
            json!({"exports": {".": "./src/index.ts"}}),
            json!({"exports": {"types": "./dist/index.d.ts", "import": "./src/index.ts"}}),
        ] {
            let p = pnpm(manifest.clone(), &[]);
            lands_on(&p, "apps/web/main.ts", "packages/core/src/index.ts");
            assert_eq!(
                p.call("apps/web/main.ts", "run", "coreFn").as_deref(),
                Some("coreFn@packages/core/src/index.ts"),
                "{manifest}"
            );
        }
    }),
    ("through_nested_conditions_whichever_the_index_holds", || {
        let exports = json!({".": {
            "types": "./dist/index.d.ts",
            "import": {"types": "./dist/index.d.mts", "default": "./src/index.ts"},
            "require": "./dist/index.cjs"}});
        lands_on(
            &pnpm(json!({"exports": exports}), &[]),
            "apps/web/main.ts",
            "packages/core/src/index.ts",
        );
    }),
    ("through_the_condition_importers_resolve_by_read_as_source_before_a_custom_one", || {
        let exports = json!({".": {
            "browserSource": "./src/browser.ts", "browser": "./build/browser.js", "types": "./build/index.d.ts",
            "import": "./build/index.js", "require": "./build/index.cjs"}});
        let p = pnpm(
            json!({"exports": exports}),
            &[(
                "packages/core/src/browser.ts",
                "export function coreFn(): number { return 5; }\n",
            )],
        );
        lands_on(&p, "apps/web/main.ts", "packages/core/src/index.ts");
    }),
    ("through_the_implementation_a_condition_names_before_a_declaration_file", || {
        let p = pnpm(
            json!({"exports": {".": {"types": "./src/index.d.ts", "import": "./src/index.ts"}}}),
            &[(
                "packages/core/src/index.d.ts",
                "export declare function coreFn(): number;\n",
            )],
        );
        lands_on(&p, "apps/web/main.ts", "packages/core/src/index.ts");
    }),
    ("never_through_build_output_that_is_on_disk_but_not_indexed", || {
        let p = pnpm(json!({"main": "./dist/index.js"}), &[]).disk(
            "packages/core/dist/index.js",
            "exports.coreFn = function () { return 1; };\n",
        );
        lands_on(&p, "apps/web/main.ts", "packages/core/src/index.ts");
    }),
    ("through_a_subpath_export_and_a_star_pattern", || {
        let p = pnpm(
            json!({"exports": {".": "./src/index.ts", "./utils": "./src/utils.ts", "./schema/*": {"import": "./src/schema/*.ts"}}}),
            &[
                ("packages/core/src/utils.ts", "export function trim(s: string): string { return s.trim(); }\n"),
                ("packages/core/src/schema/case.ts", "export const caseTable = 'case';\n"),
                ("apps/web/text.ts", "import { trim } from '@acme/core/utils';\nexport const clean = (s: string) => trim(s);\n"),
            ],
        );
        assert_eq!(
            p.call("apps/web/text.ts", "clean", "trim").as_deref(),
            Some("trim@packages/core/src/utils.ts")
        );
        assert_eq!(
            p.import("apps/web/text.ts", "@acme/core/utils").as_deref(),
            Some("file packages/core/src/utils.ts")
        );
    }),
    ("through_build_output_the_index_lacks_read_as_the_source_it_is_built_from", || {
        let p = pnpm(
            json!({"main": "./dist/cjs/index.cjs", "types": "./dist/types/index.d.ts",
                   "exports": {".": {"import": "./dist/esm/index.mjs", "require": "./dist/cjs/index.cjs"}, "./utils": "./dist/utils.js"}}),
            &[
                ("packages/core/src/utils.ts", "export function trim(s: string): string { return s.trim(); }\n"),
                ("apps/web/text.ts", "import { trim } from '@acme/core/utils';\nexport const clean = (s: string) => trim(s);\n"),
            ],
        );
        lands_on(&p, "apps/web/main.ts", "packages/core/src/index.ts");
        assert_eq!(
            p.import("apps/web/text.ts", "@acme/core/utils").as_deref(),
            Some("file packages/core/src/utils.ts")
        );
    }),
    ("through_a_path_into_its_build_output_read_as_the_source", || {
        let p = pnpm(
            json!({"main": "./lib/index.js"}),
            &[
                ("packages/core/src/strings.ts", "export function trim(s: string): string { return s.trim(); }\n"),
                ("packages/core/src/types/misc.ts", "export type Encoding = string;\n"),
                (
                    "apps/web/text.ts",
                    "import { trim } from '@acme/core/lib/strings';\nexport const clean = (s: string) => trim(s);\n",
                ),
            ],
        )
        .disk("packages/core/lib/strings.js", "exports.trim = function (s) { return s; };\n");
        assert_eq!(
            p.call("apps/web/text.ts", "clean", "trim").as_deref(),
            Some("trim@packages/core/src/strings.ts")
        );
    }),
];
