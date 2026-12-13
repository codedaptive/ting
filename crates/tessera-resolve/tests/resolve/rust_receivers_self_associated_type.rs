//! Fork rust-self-associated-type.test.ts (f2b04c92): in Rust, `Self::Error` in a signature is the enclosing impl's (or
//! trait's) own associated type, and `V::Value` an associated type of a generic's bound, never a struct of that name.
//! Fixture as in the fork's `beforeAll` (no `lib.rs`, as the fork has none).

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;

const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "[package]\nname = \"serde\"\n"),
    (
        "src/de/value.rs",
        "pub struct Error {\n    msg: String,\n}\n\npub struct Value;\n",
    ),
    (
        "src/private/de.rs",
        r#"use crate::de::value::{Error, Value};

pub trait Deserializer {
    type Error;
}

pub struct ContentDeserializer<E> {
    err: E,
}

impl<E> Deserializer for ContentDeserializer<E> {
    type Error = E;

    fn deserialize_any<V: Visitor>(self, visitor: V) -> Result<V::Value, Self::Error> {
        todo!()
    }
}
"#,
    ),
];

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_self_error_and_v_value_name_the_impls_associated_type_never_a_struct_of_that_name", || {
        // fork :57-64: the `references` edges made on line 14 (`fn deserialize_any`) from de.rs reach the impl's own
        // `type Error = E` (line 12) and nothing in `src/de/value.rs`.
        let g = Graph::index(FILES);
        let targets: Vec<String> = g
            .out_of(
                |n| n.file_path == "src/private/de.rs",
                &[EdgeKind::References],
            )
            .into_iter()
            .filter(|(e, _)| e.line == Some(14))
            .map(|(_, t)| format!("{} {}:{}", t.kind.as_str(), t.file_path, t.start_line))
            .collect();
        assert!(
            targets.contains(&"type_alias src/private/de.rs:12".to_string()),
            "{targets:?}"
        );
        let in_value: Vec<&String> = targets
            .iter()
            .filter(|t| t.contains("src/de/value.rs"))
            .collect();
        assert_eq!(in_value, Vec::<&String>::new());
    }),
];
