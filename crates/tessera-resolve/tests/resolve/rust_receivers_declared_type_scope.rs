//! Fork rust-declared-type-scope.test.ts (f2b04c92), the two cases that need the typed-receiver readers (see
//! `main.rs`): the type a Rust value is declared with, read for `reader.as_mut().m()` and calls through a `Pin`, is its
//! binding's in scope at the call. A `let` in a block the call is outside of is not it, and neither is a struct
//! literal's `reader: ...` field.
//! Fixture as in the fork's `beforeAll`; `callees(name)` is `Graph::call_targets`, the qualified names of the callees.

use crate::support::e2e::Graph;

const MAIN: &str = r#"use std::pin::Pin;

pub struct Reader;

impl Reader {
    pub fn poll_read(self: Pin<&mut Self>) {}
}

pub struct Other;

impl Other {
    pub fn poll_read(self: Pin<&mut Self>) {}
}

pub struct Holder {
    reader: Pin<Box<Other>>,
}

pub fn literal_field(mut reader: Pin<&mut Reader>) {
    let _h = Holder {
        reader: Box::pin(Other),
    };
    reader.as_mut().poll_read();
}

pub fn inner_block(mut reader: Pin<&mut Reader>, mut other: Other) {
    {
        let reader: Pin<&mut Other> = Pin::new(&mut other);
        let _ = reader;
    }
    reader.as_mut().poll_read();
}

fn main() {}
"#;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_struct_literal_field_named_like_the_value_is_no_declaration_of_it", || {
        // fork :38-44: `reader.as_mut().poll_read()` reaches `Reader::poll_read`, not the `Other::poll_read` the literal's
        // `reader: Box::pin(Other)` field would name.
        let g = Graph::index(&[
            (
                "Cargo.toml",
                "[package]\nname = \"app\"\nversion = \"0.1.0\"\n",
            ),
            ("src/main.rs", MAIN),
        ]);
        let callees = g.call_targets("src/main.rs", "literal_field");
        assert!(
            callees.contains(&"Reader::poll_read".to_string()),
            "{callees:?}"
        );
        assert!(
            !callees.contains(&"Other::poll_read".to_string()),
            "{callees:?}"
        );
    }),
    ("rit_a_let_in_a_block_the_call_is_outside_of_does_not_shadow_it", || {
        // fork :46-51: the `let reader: Pin<&mut Other>` in the inner block does not reach the call after the block.
        let g = Graph::index(&[
            (
                "Cargo.toml",
                "[package]\nname = \"app\"\nversion = \"0.1.0\"\n",
            ),
            ("src/main.rs", MAIN),
        ]);
        let callees = g.call_targets("src/main.rs", "inner_block");
        assert!(
            callees.contains(&"Reader::poll_read".to_string()),
            "{callees:?}"
        );
        assert!(
            !callees.contains(&"Other::poll_read".to_string()),
            "{callees:?}"
        );
    }),
];
