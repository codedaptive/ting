//! A call through an import of a nested workspace member links to the member package.

use serde_json::json;

use crate::support::Project;

pub(crate) const CASES: &[crate::Case] = &[
    ("a_call_through_an_import_of_a_nested_workspace_member_links_to_the_member", || {
        let p = Project::new()
            .json("package.json", json!({"name": "root", "private": true}))
            .disk("pnpm-workspace.yaml", "packages:\n  - \"apps/*\"\n  - \"packages/**/*\"\n")
            .json("apps/web/package.json", json!({"name": "@acme/web"}))
            // Imported under another name, so only the import can link the call.
            .src("apps/web/src/main.ts", "import { fmt as format } from '@acme/utils';\nexport function main() {\n  return format('x');\n}\n")
            .json("packages/internal/utils/package.json", json!({"name": "@acme/utils"}))
            .src("packages/internal/utils/index.ts", "export function fmt(s: string) {\n  return s.trim();\n}\n");
        assert_eq!(
            p.call("apps/web/src/main.ts", "main", "format").as_deref(),
            Some("fmt@packages/internal/utils/index.ts")
        );
    }),
];
