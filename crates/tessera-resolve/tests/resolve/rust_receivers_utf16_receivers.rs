//! Typed-receiver contract, added beyond the fork (no fork case): the graph stores Rust columns as UTF-16, and the
//! typed-receiver readers convert to UTF-8 only on the original, unblanked text. Non-ASCII text on the same line
//! before a typed local's declaration or its call must not move the receiver's type or the call's target. Regression:
//! a byte-offset slice of the UTF-16 column (or of the blanked text) lands inside a multi-byte character and reads a
//! different receiver.

use crate::support::e2e::Graph;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_non_ascii_text_on_the_line_before_a_typed_local_keeps_the_receivers_target", || {
        // `label` holds multi-byte text before the typed `c: Cache` and the `c.open()` call on the same line.
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"utf\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
            (
                "src/lib.rs",
                "pub struct Cache;\n\nimpl Cache {\n    pub fn open(&self) {}\n}\n\npub struct Other;\n\nimpl Other {\n    pub fn open(&self) {}\n}\n\npub fn run() {\n    let label = \"héllo ünï ✓\"; let c: Cache = Cache; c.open(); let _ = label;\n}\n",
            ),
        ]);
        assert_eq!(g.call_targets("src/lib.rs", "run"), ["Cache::open"]);
    }),
];
