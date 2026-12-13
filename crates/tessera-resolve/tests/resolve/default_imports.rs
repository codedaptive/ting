//! `import { default as X }` and `import X`: the module's default export, found through its own statement.

use serde_json::json;
use ::shared_model::EdgeKind;

use crate::support::Project;

fn shop() -> Project {
    Project::new()
        .json("package.json", json!({"name": "web", "dependencies": {"react": "^18"}}))
        // The default export is a const declared above its statement, beside a named ErrorBoundary.
        .src(
            "src/app/routes/app/root.tsx",
            "export const ErrorBoundary = () => {\n  return null;\n};\n\nconst AppRoot = () => {\n  return null;\n};\n\nexport default AppRoot;\n",
        )
        // A default export imported under a name that is not its own.
        .src(
            "src/app/routes/app/settings.tsx",
            "export default function SettingsRoute() {\n  return null;\n}\n",
        )
        .src("src/components/card.tsx", "const Card = memo(() => null);\n\nexport default Card;\n")
        // Namesakes of the importing file's local names: name matching alone could choose them.
        .src(
            "src/app/legacy.tsx",
            "export function AppRoot() {\n  return null;\n}\n\nexport function Settings() {\n  return null;\n}\n",
        )
        .src(
            "src/app/router.tsx",
            "import {\n  default as AppRoot,\n  ErrorBoundary as AppRootErrorBoundary,\n} from './routes/app/root';\nimport { default as Settings } from './routes/app/settings';\n\nexport function renderShell() {\n  return AppRoot();\n}\n",
        )
        .src(
            "src/app/AppRoutes.tsx",
            "import { default as Settings } from './routes/app/settings';\nimport { default as Tile } from '../components/card';\n\nexport function Gallery() {\n  return Tile();\n}\n",
        )
}

pub(crate) const CASES: &[crate::Case] = &[
    ("a_call_reaches_the_default_export_a_statement_names", || {
        let p = shop();
        assert_eq!(
            p.call("src/app/router.tsx", "renderShell", "AppRoot")
                .as_deref(),
            Some("AppRoot@src/app/routes/app/root.tsx")
        );
        assert_eq!(
            p.call("src/app/AppRoutes.tsx", "Gallery", "Tile")
                .as_deref(),
            Some("Card@src/components/card.tsx")
        );
    }),
    ("a_reference_to_the_default_imported_function_reaches_the_declaration_not_the_namesake", || {
        let p = shop();
        let resolved = p.resolve(
            "src/app/AppRoutes.tsx",
            "Gallery",
            "Settings",
            EdgeKind::References,
        );
        assert_eq!(
            p.describe(&resolved).as_deref(),
            Some("SettingsRoute@src/app/routes/app/settings.tsx")
        );
    }),
    ("the_import_bindings_link_the_module_or_the_named_export", || {
        let p = shop();
        let router = "src/app/router.tsx";
        assert_eq!(
            p.import(router, "AppRoot").as_deref(),
            Some("file src/app/routes/app/root.tsx")
        );
        assert_eq!(
            p.import(router, "Settings").as_deref(),
            Some("file src/app/routes/app/settings.tsx")
        );
        assert_eq!(
            p.import(router, "AppRootErrorBoundary").as_deref(),
            Some("ErrorBoundary@src/app/routes/app/root.tsx")
        );
    }),
    ("an_anonymous_default_export_is_no_node", || {
        let p = Project::new()
            .src(
                "src/anon.ts",
                "export function helper(): void {}\n\nexport default function () {\n  return 1;\n}\n",
            )
            .src(
                "src/use.ts",
                "import thing from './anon';\nexport function go() { return thing(); }\n",
            );
        // The exported `helper` beside it is not the default export.
        assert_eq!(
            p.via_import("src/use.ts", "go", "thing", EdgeKind::Calls)
                .map(|_| ()),
            None
        );
    }),
    ("the_first_exported_function_is_the_default_only_when_the_statement_names_no_node", || {
        let p = Project::new()
            .src(
                "src/store.ts",
                "export function first(): void {}\n\nexport default memo(Second);\n",
            )
            .src(
                "src/use.ts",
                "import thing from './store';\nexport function go() { return thing(); }\n",
            );
        assert_eq!(
            p.call("src/use.ts", "go", "thing").as_deref(),
            Some("first@src/store.ts")
        );
    }),
];
