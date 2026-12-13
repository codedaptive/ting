//! Qualified Swift inheritance entries, `class QC: Kit.Runner` (fork `swift-qualified-inheritance.test.ts`).
//!
//! The kernel extracts a qualified entry as its dotted path (`Kit.Runner`), as the fork does, so a qualified entry lands
//! on the nested type on its path (a-d) and a module-qualified one never lands on a project namesake (g, h); the
//! resolution of a dotted entry is unit-tested in `crates/resolve/src/driver/resolve_one_qualified_supertype_tests.rs`.
//! Not ported: j (the extraction itself, extraction's) and the wasm/kernel arms (one extractor here).

use std::sync::OnceLock;

use ::shared_model::EdgeKind;

use crate::support::e2e::Graph;

fn project() -> &'static Graph {
    static G: OnceLock<Graph> = OnceLock::new();
    G.get_or_init(|| {
        Graph::index(&[
            ("Sources/App/Kit.swift", "enum Kit {\n    protocol Runner {}\n    enum Inner {\n        protocol Deep {}\n    }\n}\n"),
            ("Sources/App/Runner.swift", "protocol Runner {}\n"),
            ("Sources/App/Errors.swift", "enum Error {}\n"),
            ("Sources/App/Operation.swift", "class Operation {}\n"),
            ("Sources/App/Uses.swift", "class QC: Kit.Runner {}\nclass QG: Kit.Runner<Int> {}\nclass QD: Kit.Inner.Deep {}\nclass B {}\nclass A: B {}\nclass X: Foundation.NSObject {}\nstruct Y: Swift.Error {}\nclass Z: Foundation.Operation {}\n"),
            ("Sources/App/View2.swift", "extension View2 { static func y() {} }\nstruct HV: SwiftUI.View2 {}\nfunc c3() { HV.y() }\n"),
        ])
    })
}

/// The `extends`/`implements` edges leaving the Swift types named `name`, by target qualified name.
fn supers(name: &str) -> Vec<String> {
    project()
        .edges()
        .into_iter()
        .filter(|e| {
            e.starts_with(&format!("extends {name} -> "))
                || e.starts_with(&format!("implements {name} -> "))
        })
        .map(|e| e.split(" -> ").nth(1).unwrap_or("").to_string())
        .collect()
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_e_an_unqualified_superclass_is_kept", || {
        assert_eq!(supers("A"), ["B (Uses.swift:4)"]);
    }),
    ("rit_f_a_module_qualified_external_type_with_no_project_declaration_gets_no_edge", || {
        assert!(supers("X").is_empty());
    }),
    ("rit_a_to_d_a_qualified_entry_lands_on_the_nested_type_on_its_path", || {
        assert_eq!(supers("QC"), ["Kit::Runner (Kit.swift:2)"]);
        assert_eq!(supers("QG"), ["Kit::Runner (Kit.swift:2)"]);
        assert_eq!(supers("QD"), ["Kit::Inner::Deep (Kit.swift:4)"]);
    }),
    ("rit_g_h_a_module_qualified_entry_never_lands_on_a_project_namesake", || {
        assert!(supers("Y").is_empty());
        assert!(supers("Z").is_empty());
    }),
    // Fork wrong (its `it.fails`, a known limit): `struct HV: SwiftUI.View2` with only a project `extension View2` gives
    // HV none of the extension's members. This pins the fork's answer.
    ("rit_i_a_module_qualified_conformance_to_an_extended_only_name_fork_answer", || {
        assert!(project()
            .edges_of_kinds("c3", "y", &[EdgeKind::Calls])
            .is_empty());
    }),
];

pub(crate) const IGNORED: &[crate::Case] = &[
    // Ignored: "fork wrong: `SwiftUI.View2` names the type the project extends, so HV gets `extension View2`'s members and `HV.y()` calls View2::y"
    ("rit_i_a_module_qualified_conformance_to_an_extended_only_name_correct_answer", || {
        assert_eq!(
            project().edges_of_kinds("c3", "y", &[EdgeKind::Calls]),
            ["calls -> Sources/App/View2.swift"]
        );
    }),
];
