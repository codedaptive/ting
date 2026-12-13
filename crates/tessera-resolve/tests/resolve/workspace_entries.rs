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

pub(crate) mod manifests;
pub(crate) mod source_tree;
