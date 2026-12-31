// codechi:test zut
use super::python_from_imports;
use std::collections::HashMap;

/// Fork name-matcher.ts:4900-4905: parenthesized imports use the bound alias and omit stars.
#[test]
fn zut_python_from_imports_aliases_and_star() {
    assert_eq!(python_from_imports("from a.b import (x, y as z)\nfrom ignored import *\n"),
        HashMap::from([("x".into(), "a.b".into()), ("z".into(), "a.b".into())]));
}
