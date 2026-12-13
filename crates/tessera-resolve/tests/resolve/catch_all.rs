//! A catch-all `"*"` path alias or a `baseUrl` makes a bare specifier the project's only when it names an indexed file
//! and no package the app declares goes by it. Asserted on the import strategy alone: keeping name matching off a
//! package's namesake in the project is the next feature's gate.

use serde_json::json;

use crate::support::Project;

fn portal() -> Project {
    Project::new()
        .json(
            "package.json",
            json!({"name": "portal", "dependencies": {
                "@mui/material": "^5.15.0", "react-final-form": "^6.5.9", "luxon": "^3.4.3", "legacy-widgets": "^1.0.0", "react": "^18"}}),
        )
        // cord-field's shape: `~/…` for the project's own files, `*` for local type declarations of untyped packages.
        .json("tsconfig.json", json!({"compilerOptions": {"baseUrl": "src", "paths": {"~/*": ["./*"], "*": ["./typings/*"]}}}))
        .src("src/components/Button.tsx", "export function Button(props: unknown) { return null; }\n")
        .src("src/components/Card.tsx", "export function Card(props: unknown) { return null; }\n")
        .src("src/components/form/Form.tsx", "export function Form() { return null; }\nexport function useForm() { return 1; }\n")
        .src("src/common/DateTime.ts", "export class DateTime {\n  static now(): DateTime { return new DateTime(); }\n}\n")
        // The catch-all does answer this package: its types live in the project.
        .src("src/typings/legacy-widgets.d.ts", "export interface WidgetOptions { name: string }\nexport declare class Widget {\n}\n")
        .src(
            "src/scenes/Page.tsx",
            "import { Button } from '@mui/material';\nimport { Form, useForm } from 'react-final-form';\nimport { DateTime } from 'luxon';\nimport { Widget } from 'legacy-widgets';\nimport { Card } from '~/components/Card';\n\nexport function Page() {\n  return null;\n}\n",
        )
}

pub(crate) const CASES: &[crate::Case] = &[
    ("a_declared_package_names_no_project_namesake", || {
        let p = portal();
        for name in ["Button", "Form", "useForm", "DateTime"] {
            assert_eq!(p.import_only("src/scenes/Page.tsx", name), None, "{name}");
        }
    }),
    ("an_alias_prefix_and_a_package_whose_types_the_catch_all_finds_reach_the_project", || {
        let p = portal();
        assert_eq!(
            p.import_only("src/scenes/Page.tsx", "Card").as_deref(),
            Some("Card@src/components/Card.tsx")
        );
        assert_eq!(
            p.import_only("src/scenes/Page.tsx", "Widget").as_deref(),
            Some("Widget@src/typings/legacy-widgets.d.ts")
        );
    }),
    ("a_catch_all_that_maps_the_import_to_a_project_file_makes_it_the_projects", || {
        let p = Project::new()
            .json("package.json", json!({"name": "shop", "dependencies": {"@mui/material": "^5.15.0", "react": "^18"}}))
            .json("tsconfig.json", json!({"compilerOptions": {"baseUrl": ".", "paths": {"*": ["src/*"]}}}))
            .src("src/components/Button.tsx", "export function Button() { return null; }\n")
            .src("src/pages/Home.tsx", "import { Button } from 'components/Button';\nexport function Home() { return null; }\n")
            .src("src/pages/Checkout.tsx", "import { Button } from '@mui/material';\nexport function Checkout() { return null; }\n");
        assert_eq!(
            p.import_only("src/pages/Home.tsx", "Button").as_deref(),
            Some("Button@src/components/Button.tsx")
        );
        assert_eq!(p.import_only("src/pages/Checkout.tsx", "Button"), None);
    }),
    ("a_declared_package_whose_alias_lands_outside_the_index_stays_outside", || {
        let p = Project::new()
            .json("package.json", json!({"name": "panel", "dependencies": {"lit": "^3.0.0", "date-fns": "^3.0.0", "config": "^3.3.0"}}))
            .json(
                "tsconfig.json",
                json!({"compilerOptions": {"baseUrl": ".", "paths": {
                    "lit/decorators": ["./node_modules/lit/decorators.js"], "*": ["src/*", "node_modules/*"]}}}),
            )
            // Installed packages: on disk, never indexed.
            .disk("node_modules/lit/decorators.js", "export function property() { return () => {}; }\n")
            .disk("node_modules/date-fns/index.js", "export function format(value) { return String(value); }\n")
            .src("src/data/zwave.ts", "export interface ConfigParam {\n  property: string;\n}\n")
            .src("src/format.ts", "export function format(value: number) { return value.toFixed(2); }\n")
            // The `config` package reads this folder at run time.
            .src("config/default.js", "const config = { port: 3000 };\nmodule.exports = config;\n")
            .src(
                "src/panel.ts",
                "import { property } from 'lit/decorators';\nimport { format } from 'date-fns';\nimport config from 'config';\n\nexport class Panel {\n}\n",
            );
        for name in ["property", "format", "config"] {
            assert_eq!(p.import_only("src/panel.ts", name), None, "{name}");
        }
    }),
];
