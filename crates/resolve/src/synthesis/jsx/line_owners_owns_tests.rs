// codechi:test rit
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

use super::line_owners::LineOwners;

fn owners() -> LineOwners {
    LineOwners {
        values: vec![node("v", NodeKind::Constant, "V", "V", "src/a.jsx", Language::Jsx, 1)],
        file: Some(node("f", NodeKind::File, "a.jsx", "a.jsx", "src/a.jsx", Language::Jsx, 1)),
        held: vec![0, 0, 1, 2, 0],
        values_on: vec![0, 1, 1, 1, 2],
    }
}

#[test]
fn the_file_owns_the_lines_no_node_holds_and_any_past_its_last() {
    // 4fdda779 callback-synthesizer.ts:2693: `(line) => !held[line]`.
    let owners = owners();
    assert_eq!(owners.owns("f", 1), Some(true));
    assert_eq!(owners.owns("f", 2), Some(false));
    assert_eq!(owners.owns("f", 3), Some(false));
    assert_eq!(owners.owns("f", 9), Some(true));
}

#[test]
fn a_value_owns_its_unheld_unshared_lines_and_a_function_nothing_by_line() {
    // 4fdda779 callback-synthesizer.ts:2692: `held[line] !== 1 && valuesOn[line] === 1`.
    let owners = owners();
    assert_eq!(owners.owns("v", 1), Some(true));
    assert_eq!(owners.owns("v", 2), Some(false));
    assert_eq!(owners.owns("v", 3), Some(true));
    assert_eq!(owners.owns("v", 4), Some(false));
    assert_eq!(owners.owns("fn", 1), None);
}
