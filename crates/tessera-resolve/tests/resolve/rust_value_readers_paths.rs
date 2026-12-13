//! Rust path values: fork `rustValueType`, name-matcher.ts:12533-12542; unread receivers fall back to name matching.

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_path_constant_initializer_leaves_method_to_name_matching", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n"),
            (
                "src/main.rs",
                "struct Scalar;\nimpl Scalar {\n    fn combine(&self) {}\n}\nfn use_value() {\n    let x = Scalar::ONE;\n    x.combine();\n}\n",
            ),
        ]);
        let calls = g.out_of(|n| n.name == "use_value", &[EdgeKind::Calls]);
        let (edge, target) = calls.iter().find(|(_, n)| n.name == "combine").expect("combine call");
        assert_eq!(target.file_path, "src/main.rs");
        assert_eq!(target.start_line, 3);
        assert_eq!(edge.metadata.as_ref().and_then(|m| m.get("confidence")).and_then(|v| v.as_f64()), Some(0.7));
    }),
];
