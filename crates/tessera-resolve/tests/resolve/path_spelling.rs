//! Issue #2577: an import spelled with a trailing slash, a `.` or `..` segment or a doubled slash names the same file
//! as the plain spelling. A trailing slash still names the folder.

use serde_json::json;

use crate::support::Project;

const CHART: &str = "export default function ChartView() { return null; }\nexport function Legend() { return 1; }\n";

/// A file that imports `Legend` through `spec` and loads the module lazily.
fn app(spec: &str) -> String {
    format!("import {{ Legend }} from '{spec}';\nconst Chart = lazy(() => import('{spec}'));\nexport function App() {{ Legend(); return null; }}\n")
}

fn project() -> Project {
    Project::new()
        .json("package.json", json!({"name": "root", "private": true, "workspaces": ["packages/*"], "dependencies": {"react": "^18"}}))
        .src("src/widgets/Chart/index.tsx", CHART)
        .src("src/Plain.tsx", &app("@/widgets/Chart"))
        .src("src/TrailingSlash.tsx", &app("@/widgets/Chart/"))
        .src("src/DotSegment.tsx", &app("src/widgets/./Chart"))
        .src("src/DoubleSlash.tsx", &app("@/widgets//Chart"))
        .src("src/DotDot.tsx", &app("@/other/../widgets/Chart"))
        .src("src/other/x.ts", "export const x = 1;\n")
        // A trailing slash names the folder, not the file beside it.
        .src("src/cards/Card.tsx", "export function Legend() { return 2; }\n")
        .src("src/cards/Card/index.tsx", CHART)
        .src("src/Folder.tsx", &app("@/cards/Card/"))
        .json("packages/ui/package.json", json!({"name": "@acme/ui"}))
        .src("packages/ui/index.tsx", CHART)
        .src("packages/ui/widgets/legend.ts", "export function Legend() { return 3; }\n")
        .json("packages/app/package.json", json!({"name": "app", "dependencies": {"@acme/ui": "workspace:*", "react": "^18"}}))
        .src("packages/app/src/Member.tsx", &app("@acme/ui/"))
        .src(
            "packages/app/src/MemberPath.ts",
            "import { Legend } from '@acme/ui/./widgets/legend';\nexport function show() { return Legend(); }\n",
        )
}

/// What the plain spelling gives: the file import and the named import.
fn linked(p: &Project, file: &str, spec: &str, module: &str) {
    assert_eq!(
        p.import(file, spec).as_deref(),
        Some(format!("file {module}").as_str()),
        "{file} imports {spec}"
    );
    assert_eq!(
        p.call(file, "App", "Legend").as_deref(),
        Some(format!("Legend@{module}").as_str()),
        "{file} calls Legend"
    );
}

pub(crate) const CASES: &[crate::Case] = &[
    ("links_like_the_plain_spelling", || {
        linked(
            &project(),
            "src/Plain.tsx",
            "@/widgets/Chart",
            "src/widgets/Chart/index.tsx",
        );
    }),
    ("with_a_trailing_slash", || {
        linked(
            &project(),
            "src/TrailingSlash.tsx",
            "@/widgets/Chart/",
            "src/widgets/Chart/index.tsx",
        );
    }),
    ("with_a_dot_segment_a_doubled_slash_and_a_dot_dot_segment", || {
        let p = project();
        linked(
            &p,
            "src/DotSegment.tsx",
            "src/widgets/./Chart",
            "src/widgets/Chart/index.tsx",
        );
        linked(
            &p,
            "src/DoubleSlash.tsx",
            "@/widgets//Chart",
            "src/widgets/Chart/index.tsx",
        );
        linked(
            &p,
            "src/DotDot.tsx",
            "@/other/../widgets/Chart",
            "src/widgets/Chart/index.tsx",
        );
    }),
    ("a_trailing_slash_names_the_folder_not_a_same_named_file_beside_it", || {
        let p = project();
        linked(
            &p,
            "src/Folder.tsx",
            "@/cards/Card/",
            "src/cards/Card/index.tsx",
        );
        assert_ne!(
            p.call("src/Folder.tsx", "App", "Legend").as_deref(),
            Some("Legend@src/cards/Card.tsx")
        );
    }),
    ("through_a_workspace_member", || {
        let p = project();
        linked(
            &p,
            "packages/app/src/Member.tsx",
            "@acme/ui/",
            "packages/ui/index.tsx",
        );
        assert_eq!(
            p.import(
                "packages/app/src/MemberPath.ts",
                "@acme/ui/./widgets/legend"
            )
            .as_deref(),
            Some("file packages/ui/widgets/legend.ts")
        );
        assert_eq!(
            p.call("packages/app/src/MemberPath.ts", "show", "Legend")
                .as_deref(),
            Some("Legend@packages/ui/widgets/legend.ts")
        );
    }),
];
