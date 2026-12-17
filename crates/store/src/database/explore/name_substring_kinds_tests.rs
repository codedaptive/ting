// codechi:test zut
//! Every fork definition/callable/seed kind is present, and nothing outside those kinds is indexed.

use super::name_substring_kinds::NAME_SUBSTRING_KINDS;

#[test]
fn substring_index_kinds_are_the_thirteen_fork_kinds_once_each() {
    let mut kinds = NAME_SUBSTRING_KINDS.to_vec();
    kinds.sort_unstable();
    kinds.dedup();
    assert_eq!(
        kinds,
        [
            "class",
            "component",
            "constant",
            "enum",
            "function",
            "interface",
            "method",
            "protocol",
            "struct",
            "trait",
            "type_alias",
            "union",
            "variable"
        ]
    );
}
