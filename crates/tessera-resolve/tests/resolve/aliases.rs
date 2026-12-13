//! tsconfig path aliases: the import picks the alias-mapped file, not a namesake elsewhere.

use serde_json::json;
use ::shared_model::EdgeKind;

use crate::support::Project;

pub(crate) const CASES: &[crate::Case] = &[
    ("an_aliased_import_resolves_to_the_alias_mapped_file_not_a_same_named_one", || {
        let p = Project::new()
            .src("src/utils/format.ts", "export function pickMe(): number { return 1; }\n")
            .src("src/legacy/format.ts", "export function pickMe(): number { return 99; }\n")
            .src(
                "src/main.ts",
                "import { pickMe } from '@utils/format';\nexport function go(): number { return pickMe(); }\n",
            )
            .json("tsconfig.json", json!({"compilerOptions": {"baseUrl": "./src", "paths": {"@utils/*": ["utils/*"]}}}));
        assert_eq!(
            p.call("src/main.ts", "go", "pickMe").as_deref(),
            Some("pickMe@src/utils/format.ts")
        );
        assert_eq!(
            p.import("src/main.ts", "pickMe").as_deref(),
            Some("pickMe@src/utils/format.ts")
        );
    }),
    ("falls_back_to_the_relative_import_without_a_tsconfig", || {
        let p = Project::new()
            .src("src/a.ts", "export function aFn(): void {}\n")
            .src(
                "src/b.ts",
                "import { aFn } from './a';\nexport function bFn(): void { aFn(); }\n",
            );
        assert_eq!(
            p.call("src/b.ts", "bFn", "aFn").as_deref(),
            Some("aFn@src/a.ts")
        );
    }),
    ("an_empty_capture_of_a_wildcard_pattern_links_nothing_but_a_real_segment_does", || {
        let p = Project::new()
            .json("tsconfig.json", json!({"compilerOptions": {"baseUrl": "src", "paths": {"@x/*/index": ["widgets/*/index"]}}}))
            .src("src/index.ts", "export function trap(): number { return 1; }\n")
            .src("src/widgets/index.ts", "export function trap(): number { return 0; }\n")
            .src("src/widgets/button/index.ts", "export function press(): number { return 2; }\n")
            .src(
                "src/main.ts",
                "import { trap as caught } from '@x/index';\nimport { press } from '@x/button/index';\nexport function go(): number { return caught() + press(); }\n",
            );
        // The overlapping import names no project file: the alias `caught` stays unlinked.
        assert_eq!(p.call("src/main.ts", "go", "caught"), None);
        // The pattern still serves a specifier with a segment for `*`.
        assert_eq!(
            p.call("src/main.ts", "go", "press").as_deref(),
            Some("press@src/widgets/button/index.ts")
        );
    }),
    ("an_import_spelled_with_the_emitted_extension_reaches_the_source", || {
        let p = Project::new()
            .src("shared/util.ts", "export function renderDockStyles(): string { return 'a'; }\n")
            .src("other/util.ts", "export function renderDockStyles(): string { return 'b'; }\n")
            .src(
                "shared/engine.ts",
                "import { renderDockStyles } from './util.js';\nexport function wrap(): string { return renderDockStyles(); }\n",
            );
        assert_eq!(
            p.call("shared/engine.ts", "wrap", "renderDockStyles")
                .as_deref(),
            Some("renderDockStyles@shared/util.ts")
        );
        let _ = EdgeKind::Calls;
    }),
];
