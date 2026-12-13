//! A barrel's own `export { A, B as C } from './x'` links each name to what its module exports under it.

use serde_json::json;

use crate::support::Project;

fn app() -> Project {
    Project::new().json(
        "package.json",
        json!({"name": "app", "private": true, "dependencies": {"react": "^18", "lodash": "^4"}}),
    )
}

pub(crate) const CASES: &[crate::Case] = &[
    ("passes_on_the_modules_own_export_not_a_namesake_elsewhere", || {
        let p = app()
            .src(
                "src/table/context/index.ts",
                "export { Provider, Lonely } from './context';\nexport { Provider as TableProvider } from './context';\n",
            )
            .src("src/table/context/context.tsx", "export const Provider = 1;\nexport const Lonely = 2;\n")
            .src("src/grid/context.ts", "export const Provider = 3;\nexport const Lonely = 4;\n");
        let barrel = "src/table/context/index.ts";
        assert_eq!(
            p.import(barrel, "Provider").as_deref(),
            Some("Provider@src/table/context/context.tsx")
        );
        assert_eq!(
            p.import(barrel, "Lonely").as_deref(),
            Some("Lonely@src/table/context/context.tsx")
        );
    }),
    ("follows_a_module_that_passes_the_name_on_itself", || {
        let p = app()
            .src("src/kit/index.ts", "export { Button } from './inner';\n")
            .src(
                "src/kit/inner.ts",
                "export { Button } from './button/button';\n",
            )
            .src(
                "src/kit/button/button.tsx",
                "export function Button() {\n  return null;\n}\n",
            )
            .src(
                "src/legacy/Button.tsx",
                "export function Button() {\n  return null;\n}\n",
            );
        assert_eq!(
            p.import("src/kit/index.ts", "Button").as_deref(),
            Some("Button@src/kit/button/button.tsx")
        );
        assert_eq!(
            p.import("src/kit/inner.ts", "Button").as_deref(),
            Some("Button@src/kit/button/button.tsx")
        );
    }),
    ("leaves_a_name_a_package_passes_on_to_the_package", || {
        let p = app()
            .src(
                "src/hooks/index.ts",
                "export { debounce } from 'lodash';\nexport { useCounter } from './counter';\n",
            )
            .src(
                "src/hooks/counter.ts",
                "export function useCounter() {\n  return 0;\n}\n",
            )
            .src(
                "src/legacy/timing.ts",
                "export function debounce() {\n  return 0;\n}\n",
            );
        // The import strategy links nothing for `debounce`; keeping name matching off the namesake is the next feature's gate.
        assert_eq!(p.import_only("src/hooks/index.ts", "debounce"), None);
        assert_eq!(
            p.import("src/hooks/index.ts", "useCounter").as_deref(),
            Some("useCounter@src/hooks/counter.ts")
        );
    }),
    ("two_modules_passing_the_same_name_on_are_ambiguous", || {
        let p = app()
            .src("src/a.ts", "export function dup() {}\n")
            .src("src/b.ts", "export function dup() {}\n")
            .src(
                "src/barrel.ts",
                "export { dup } from './a';\nexport { dup } from './b';\n",
            );
        assert_eq!(p.import_only("src/barrel.ts", "dup"), None);
    }),
];
