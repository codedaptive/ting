//! Fork name-matcher.ts f2b04c92:13006-13007: lexical eligibility precedes exact-name ranking. These fixtures have
//! no methods, isolating the nested-function prerequisite from the shared Rust routing's bare-call/method filtering.

use crate::support::e2e::Graph;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_nested_function_is_not_a_bare_name_candidate_outside_its_body_scope", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", "fn outer() {\nfn take() {}\ntake();\n}\npub fn take() {}\npub fn caller() { take(); }\n"),
        ]);
        assert_eq!(
            g.calls_of("src/lib.rs", "caller"),
            ["function take src/lib.rs:5"]
        );
        assert_eq!(
            g.calls_of("src/lib.rs", "outer"),
            ["function outer::take src/lib.rs:2"]
        );
    }),
    ("rit_an_unreachable_nested_function_cannot_be_the_only_candidate", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            (
                "src/lib.rs",
                "fn outer() {\nfn hidden() {}\n}\npub fn caller() { hidden(); }\n",
            ),
        ]);
        assert!(g.calls_of("src/lib.rs", "caller").is_empty());
    }),
    ("rit_type_labels_generics_and_later_lets_do_not_shadow_a_call_without_a_method_namesake", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", "pub fn take() {}\npub fn type_label(callback: fn(take: i32)) { take(); }\npub fn generic<T: Fn(i32)>(callback: T) { take(); }\npub fn after_binding() { take(); let take = || {}; take(); }\n"),
        ]);
        for caller in ["type_label", "generic", "after_binding"] {
            assert_eq!(
                g.calls_of("src/lib.rs", caller),
                ["function take src/lib.rs:1"]
            );
        }
    }),
];
