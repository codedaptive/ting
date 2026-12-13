//! Two apps with their own `baseUrl` (berry's shape), and a root catch-all `"*"` beside a folder named like a dependency
//! (tsconfig-baseurl-imports.test.ts 175-420).

use serde_json::json;
use ::shared_model::EdgeKind;

use crate::support::Project;

fn apps() -> Project {
    Project::new()
        .json("package.json", json!({"name": "admin-templates", "private": true}))
        .json("vite/package.json", json!({"name": "vite-app", "dependencies": {"react": "^18", "react-router-dom": "^6", "lodash": "^4"}}))
        .json("vite/jsconfig.json", json!({"compilerOptions": {"baseUrl": "src", "jsx": "react-jsx"}}))
        .src(
            "vite/src/routes/MainRoutes.jsx",
            "import MainLayout from 'layout/MainLayout';\nimport Loadable from 'ui-component/Loadable';\n\nconst MainRoutes = {\n  path: '/',\n};\n\nexport default MainRoutes;\n",
        )
        .src("vite/src/layout/MainLayout/index.jsx", "export default function MainLayout() {\n  return null;\n}\n")
        .src("vite/src/ui-component/Loadable.jsx", "export default function Loadable(Component) {\n  return Component;\n}\n")
        .src(
            "vite/src/views/dashboard/Default/index.jsx",
            "import { formatDate } from 'utils/format';\n\nexport default function Dashboard() {\n  return formatDate(1);\n}\n",
        )
        .src("vite/src/utils/format.js", "export function formatDate(d) {\n  return String(d);\n}\n")
        // A one-segment specifier, and a binding named like another module.
        .src("vite/src/config.js", "export const DEFAULT_THEME_MODE = 'system';\nexport const themes = ['light', 'dark'];\n")
        .src("vite/src/themes/index.jsx", "export default function ThemeCustomization({ children }) {\n  return children;\n}\n")
        .src(
            "vite/src/layout/Customization/index.jsx",
            "import { DEFAULT_THEME_MODE, themes } from 'config';\n\nexport default function Customization() {\n  return themes.includes(DEFAULT_THEME_MODE);\n}\n",
        )
        .import_node("vite/src/layout/Customization/index.jsx", "config")
        // A folder named like a dependency, and a file named like a Node built-in.
        .src("vite/src/lodash/index.js", "export function debounce(fn) {\n  return fn;\n}\n")
        .src("vite/src/events.js", "export class EventEmitter {}\n")
        .src(
            "vite/src/hooks/useSearch.js",
            "import { debounce } from 'lodash';\nimport { EventEmitter } from 'events';\n\nexport function useSearch() {\n  return debounce(() => new EventEmitter());\n}\n",
        )
        .src("vite/src/components/BasePanel.js", "export default class BasePanel {}\n")
        .src(
            "vite/src/components/Panel.js",
            "import BasePanel from 'components/BasePanel';\n\nexport class Panel extends BasePanel {}\n",
        )
        .json("remix/package.json", json!({"name": "remix-app", "dependencies": {"react": "^18"}}))
        .json("remix/jsconfig.json", json!({"compilerOptions": {"baseUrl": "app"}}))
        .src("remix/app/utils/format.js", "export function formatDate(d) {\n  return d.toISOString();\n}\n")
        .src(
            "remix/app/routes/index.jsx",
            "import { formatDate } from 'utils/format';\n\nexport default function Index() {\n  return formatDate(new Date());\n}\n",
        )
}

pub(crate) const CASES: &[crate::Case] = &[
    ("links_an_import_written_from_base_url_to_the_file_it_names", || {
        let p = apps();
        let file = "vite/src/routes/MainRoutes.jsx";
        assert_eq!(
            p.import(file, "layout/MainLayout").as_deref(),
            Some("file vite/src/layout/MainLayout/index.jsx")
        );
        assert_eq!(
            p.import(file, "ui-component/Loadable").as_deref(),
            Some("file vite/src/ui-component/Loadable.jsx")
        );
    }),
    ("links_a_one_segment_module_and_reads_a_binding_named_like_another_module_as_the_binding", || {
        let p = apps();
        let file = "vite/src/layout/Customization/index.jsx";
        assert_eq!(
            p.import(file, "config").as_deref(),
            Some("file vite/src/config.js")
        );
        assert_eq!(
            p.import(file, "themes").as_deref(),
            Some("themes@vite/src/config.js")
        );
    }),
    ("calls_the_importing_apps_own_function_not_the_other_apps_namesake", || {
        let p = apps();
        assert_eq!(
            p.call(
                "vite/src/views/dashboard/Default/index.jsx",
                "Dashboard",
                "formatDate"
            )
            .as_deref(),
            Some("formatDate@vite/src/utils/format.js")
        );
        assert_eq!(
            p.call("remix/app/routes/index.jsx", "Index", "formatDate")
                .as_deref(),
            Some("formatDate@remix/app/utils/format.js")
        );
    }),
    ("keeps_a_declared_package_and_a_node_built_in_out_of_same_named_project_files", || {
        let p = apps();
        assert_eq!(
            p.import_only("vite/src/hooks/useSearch.js", "debounce"),
            None
        );
        assert_eq!(
            p.import_only("vite/src/hooks/useSearch.js", "EventEmitter"),
            None
        );
    }),
    ("keeps_the_extends_edge_of_a_class_whose_base_is_imported_from_base_url", || {
        let p = apps();
        let resolved = p.resolve(
            "vite/src/components/Panel.js",
            "Panel",
            "BasePanel",
            EdgeKind::Extends,
        );
        assert_eq!(
            p.describe(&resolved).as_deref(),
            Some("BasePanel@vite/src/components/BasePanel.js")
        );
    }),
    ("a_root_catch_all_resolves_the_projects_own_module_and_leaves_the_dependency_alone", || {
        let p = Project::new()
            .json("package.json", json!({"name": "star-app", "dependencies": {"axios": "^1", "react": "^18"}}))
            .json("jsconfig.json", json!({"compilerOptions": {"paths": {"*": ["./src/*"]}}}))
            // The app's own configured client, in a folder named after the package it wraps.
            .src("src/axios/index.js", "import axios from 'axios';\n\nconst instance = axios.create({ baseURL: '/api' });\n\nexport default instance;\n")
            .src("src/components/Button.jsx", "export default function Button() {\n  return null;\n}\n")
            .src(
                "src/App.jsx",
                "import axios from 'axios';\nimport Button from 'components/Button';\n\nexport default function App() {\n  return axios.get('/users');\n}\n",
            );
        assert_eq!(
            p.import("src/App.jsx", "Button").as_deref(),
            Some("file src/components/Button.jsx")
        );
        assert_eq!(p.import_only("src/App.jsx", "axios"), None);
    }),
];
