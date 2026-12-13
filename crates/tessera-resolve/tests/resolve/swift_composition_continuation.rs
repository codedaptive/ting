//! A Swift type with a composition typealias continued on `&` lines resolves whole (fork
//! `swift-composition-continuation.test.ts`, its indexed-project half). Not ported: the `joinSwiftCompositionContinuations`
//! rewrite itself, which is extraction (extraction's).

use ::shared_model::EdgeKind;

use crate::support::e2e::Graph;

const SERVICES: &str = "enum StatusEditor {}
extension StatusEditor {
    enum AutocompleteService { protocol Client {} }
    enum PostingService { protocol Client {} }
}
enum Assistant {
    static func prewarm() {}
}
";

const STORE: &str = "extension StatusEditor {
    final class EditorStore {
        typealias EditorClient = AutocompleteService.Client
          & PostingService.Client
        var client: (any EditorClient)?
        init() {
            #if !targetEnvironment(macCatalyst)
              Assistant.prewarm()
            #endif
        }
        func post() -> Bool { validate() }
        func validate() -> Bool { true }
    }
}
";

pub(crate) const IGNORED: &[crate::Case] = &[
    // Ignored: "kernel: the `&` continuation lines are a parse error the kernel defers to the wasm extractor (which joins them first), and this crate has no wasm extractor"
    ("rit_a_type_with_a_composition_typealias_resolves_its_calls_and_composed_protocols", || {
        let g = Graph::index(&[
            ("Sources/Editor/Services.swift", SERVICES),
            ("Sources/Editor/EditorStore.swift", STORE),
        ]);
        assert_eq!(
            g.edges_from(
                "StatusEditor::EditorStore::post",
                "validate",
                &[EdgeKind::Calls]
            ),
            ["calls -> method StatusEditor::EditorStore::validate"]
        );
        let alias: Vec<String> = g
            .callees()
            .into_iter()
            .filter(|e| e.contains(" EditorClient -> "))
            .collect();
        for client in ["AutocompleteService::Client", "PostingService::Client"] {
            assert!(
                alias
                    .iter()
                    .any(|e| e.contains(&format!("-> StatusEditor::{client} "))),
                "{alias:?}"
            );
        }
    }),
];
