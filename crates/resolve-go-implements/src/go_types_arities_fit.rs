//! `GoTypes::arities_fit`: whether a Go type declares each wanted method at a wanted arity (fork 4fdda779,
//! callback-synthesizer.ts:1334-1353, `aritiesFit`).

use crate::go_types::{GoArities, GoTypes};

impl GoTypes<'_> {
    /// Whether, for each method in `wanted` with known arities that the type's `method_arities` also knows, one of
    /// the type's arities is one of the wanted ones. A method either side cannot read rules nothing out; an empty
    /// wanted set fits nothing.
    pub(crate) fn arities_fit(&self, type_id: &str, wanted: &GoArities) -> bool {
        let have = self.method_arities(type_id);
        wanted.iter().all(|(name, arities)| match (arities, have.get(name)) {
            (Some(arities), Some(Some(got))) => arities.iter().any(|arity| got.contains(arity)),
            _ => true,
        })
    }
}
