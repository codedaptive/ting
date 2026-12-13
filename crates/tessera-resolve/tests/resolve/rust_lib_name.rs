//! A workspace crate whose manifest sets `[lib] name` is reached by that name alone: a member that depends on package
//! `axum-core` (`[lib] name = "other"`) calls its function through `use other::…`, and `use axum_core::…` reaches
//! nothing of it.

use crate::support::e2e::Graph;

const PING: &str = "function ping core/src/lib.rs:1";

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_crate_resolves_only_by_its_lib_name", || {
        for (app_lib, reaches) in [
            ("use other::ping;\npub fn go() { ping(); }\n", true),
            ("use axum_core::ping;\npub fn go() { ping(); }\n", false),
        ] {
            let g = Graph::index(&[
                ("Cargo.toml", "[workspace]\nmembers = [\"core\", \"app\"]\n"),
                ("core/Cargo.toml", "[package]\nname = \"axum-core\"\nversion = \"0.1.0\"\n\n[lib]\nname = \"other\"\n"),
                ("core/src/lib.rs", "pub fn ping() {}\n"),
                (
                    "app/Cargo.toml",
                    "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\naxum-core = { path = \"../core\" }\n",
                ),
                ("app/src/lib.rs", app_lib),
            ]);
            let calls = g.calls_of("app/src/lib.rs", "go");
            assert_eq!(calls.iter().any(|c| c == PING), reaches, "{app_lib}: {calls:?}");
        }
    }),
];
