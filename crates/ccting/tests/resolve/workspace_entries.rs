// codechi:test zit
//! A workspace member imported by name lands on the entry its manifest declares (#2502), and a package an npm `file:`
//! dependency points at is imported by its name (#2456).

use serde_json::{json, Value};

use crate::support::Project;

/// A pnpm workspace whose `@acme/core` member has `core` merged into its manifest, plus `extra` files.
fn pnpm(core: Value, extra: &[(&str, &str)]) -> Project {
    let mut manifest = json!({"name": "@acme/core"});
    manifest
        .as_object_mut()
        .unwrap()
        .extend(core.as_object().unwrap().clone());
    let mut p = Project::new()
        .json("package.json", json!({"name": "repo", "private": true}))
        .disk(
            "pnpm-workspace.yaml",
            "packages:\n  - \"packages/*\"\n  - \"apps/*\"\n",
        )
        .json("packages/core/package.json", manifest)
        .src(
            "packages/core/src/index.ts",
            "export function coreFn(): number { return 1; }\n",
        )
        .json(
            "apps/web/package.json",
            json!({"name": "@acme/web", "dependencies": {"@acme/core": "workspace:*"}}),
        )
        .src(
            "apps/web/main.ts",
            "import { coreFn } from '@acme/core';\nexport const run = () => coreFn();\n",
        );
    for (path, content) in extra {
        p = p.src(path, content);
    }
    p
}

fn lands_on(p: &Project, file: &str, module: &str) {
    assert_eq!(
        p.import(file, "@acme/core").as_deref(),
        Some(format!("file {module}").as_str())
    );
}

#[test]
fn through_main_module_types_and_exports_forms() {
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
}

#[test]
fn through_nested_conditions_whichever_the_index_holds() {
    let exports = json!({".": {
        "types": "./dist/index.d.ts",
        "import": {"types": "./dist/index.d.mts", "default": "./src/index.ts"},
        "require": "./dist/index.cjs"}});
    lands_on(
        &pnpm(json!({"exports": exports}), &[]),
        "apps/web/main.ts",
        "packages/core/src/index.ts",
    );
}

#[test]
fn through_the_condition_importers_resolve_by_read_as_source_before_a_custom_one() {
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
}

#[test]
fn through_the_implementation_a_condition_names_before_a_declaration_file() {
    let p = pnpm(
        json!({"exports": {".": {"types": "./src/index.d.ts", "import": "./src/index.ts"}}}),
        &[(
            "packages/core/src/index.d.ts",
            "export declare function coreFn(): number;\n",
        )],
    );
    lands_on(&p, "apps/web/main.ts", "packages/core/src/index.ts");
}

#[test]
fn never_through_build_output_that_is_on_disk_but_not_indexed() {
    let p = pnpm(json!({"main": "./dist/index.js"}), &[]).disk(
        "packages/core/dist/index.js",
        "exports.coreFn = function () { return 1; };\n",
    );
    lands_on(&p, "apps/web/main.ts", "packages/core/src/index.ts");
}

#[test]
fn through_a_subpath_export_and_a_star_pattern() {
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
}

#[test]
fn through_build_output_the_index_lacks_read_as_the_source_it_is_built_from() {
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
}

#[test]
fn through_a_path_into_its_build_output_read_as_the_source() {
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
}

#[test]
fn through_the_source_tree_a_build_folder_mirrors() {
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
}

#[test]
fn through_exports_first_then_the_roots_main_style_fields() {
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
}

#[test]
fn build_output_with_no_clear_source_links_nothing_new() {
    let p = pnpm(json!({"main": "./dist/bundle.js"}), &[]);
    assert_eq!(p.import("apps/web/main.ts", "@acme/core"), None);
}

#[test]
fn a_same_named_private_function_does_not_take_the_packages_callers() {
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
}

fn file_dep(spec: &str) -> Project {
    Project::new()
        .json("packages/common/package.json", json!({"name": "acme-shared", "version": "1.0.0"}))
        .src("packages/common/utils.ts", "export function formatLabel(name: string): string { return name.trim(); }\nexport function isAdmin(role: string): boolean { return role === 'admin'; }\n")
        .json("packages/api/package.json", json!({"name": "acme-api", "dependencies": {"acme-shared": spec}}))
        .src(
            "packages/api/src/handler.ts",
            "import { formatLabel, isAdmin } from 'acme-shared/utils';\nexport function handleRequest(name: string, role: string): string {\n  return isAdmin(role) ? formatLabel(name) : 'forbidden';\n}\n",
        )
        // A same-named function nearer the caller, which name matching would pick.
        .src("packages/api/src/format.ts", "export function formatLabel(name: string): string { return '!' + name; }\n")
}

#[test]
fn a_file_or_link_dependency_without_root_workspaces_is_imported_by_name() {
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
}

#[test]
fn a_dependency_the_root_manifest_declares_counts_for_every_file() {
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
}

#[test]
fn a_file_dependency_counts_only_under_the_manifest_that_declares_it() {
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
}

#[test]
fn a_file_dependency_reads_the_targets_own_exports() {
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
}
