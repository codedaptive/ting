// codechi:test zit
//! Tests for `opens_generic`.

use super::{group_rust_tokens, lex_rust_tokens, opens_generic};

/// Whether the selected `<` or `<<` in `source` opens generic arguments.
fn selected_opens(source: &str, selected: usize) -> bool {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let at = tree
        .iter()
        .enumerate()
        .filter(|(_, token)| matches!(&source[token.start..token.end], "<" | "<<"))
        .nth(selected)
        .map(|(at, _)| at)
        .expect("a selected < in the source");
    opens_generic(source, &tree, at)
}

macro_rules! generic_case {
    ($name:ident, $source:expr, $selected:expr, $expected:expr) => {
        #[test]
        fn $name() {
            assert_eq!(
                selected_opens($source, $selected),
                $expected,
                "source: {}",
                $source
            );
        }
    };
}

generic_case!(detects_generic_turbofish, "f::<A, B>()", 0, true);
generic_case!(detects_generic_after_cast, "x as Vec<u8>", 0, true);
generic_case!(contract_generic_compare_bare_dyn, "dyn Tr<u8>", 0, false);
generic_case!(detects_generic_in_annotation, "x: HashMap<K, V>", 0, true);
generic_case!(detects_generic_in_return_type, "-> Box<u8>", 0, true);
generic_case!(detects_generic_in_reference_type, "x: &Vec<u8>", 0, true);
generic_case!(
    detects_generic_in_lifetime_reference_type,
    "-> &'a Vec<u8>",
    0,
    true
);
generic_case!(
    detects_generic_in_qualified_annotation,
    "x: std::vec::Vec<u8>",
    0,
    true
);
generic_case!(
    detects_generic_in_absolute_cast_type,
    "x as ::std::vec::Vec<u8>",
    0,
    true
);
generic_case!(detects_generic_nested_type, "x: Vec<Vec<u8>>", 1, true);
generic_case!(
    detects_generic_after_type_argument_comma,
    "x: HashMap<K, Vec<u8>>",
    1,
    true
);
generic_case!(
    contract_generic_compare_impl_bound_link,
    "impl A + B<u8>",
    0,
    false
);
generic_case!(
    contract_generic_compare_closure_annotation,
    "|a: HashMap<K, V>|",
    0,
    true
);
generic_case!(
    contract_generic_compare_sum_after_cast,
    "x as usize + n < len",
    0,
    false
);
generic_case!(
    contract_generic_compare_cast_dyn_reference,
    "x as &dyn Tr<u8>",
    0,
    true
);

generic_case!(detects_generic_not_simple_comparison, "a < b", 0, false);
generic_case!(detects_generic_not_shift, "a << g()", 0, false);
generic_case!(detects_generic_not_call_comparison, "f() < b", 0, false);
generic_case!(
    detects_generic_not_method_comparison,
    "x.len() < 3",
    0,
    false
);
generic_case!(detects_generic_not_sum_comparison, "a + b < c", 0, false);
generic_case!(
    detects_generic_not_reference_comparison,
    "&a < &b",
    0,
    false
);
generic_case!(detects_generic_not_path_comparison, "a::B < c", 0, false);
generic_case!(
    detects_generic_not_associated_constant_comparison,
    "Self::MAX < x",
    0,
    false
);
generic_case!(detects_generic_not_bare_reference, "&Vec<u8>", 0, false);
generic_case!(detects_generic_not_bare_path, "a::Vec<u8>", 0, false);
generic_case!(detects_generic_not_qualified_path, "< T as Tr >", 0, false);
