// codechi:test zut
use super::crosses_unit::crosses_unit;
use std::cell::Cell;

/// The fake units: `a/` and `b/` are crates, `a/inner/` a crate inside `a`; anything else is in no unit.
fn unit_of(file: &str) -> Option<String> {
    ["a/inner", "a", "b"].into_iter().find(|u| file.starts_with(&format!("{u}/"))).map(str::to_string)
}

macro_rules! rows {
    ($(($test:ident, $target:expr, [$($file:expr),*], $expected:expr)),+ $(,)?) => {
        $(#[test] fn $test() { assert_eq!(crosses_unit(&unit_of, $target, [$($file),*]), $expected); })+
    };
}

rows!(
    (zut_crosses_no_uses, "a/x.rs", [], false),
    (zut_crosses_same_unit, "a/x.rs", ["a/y.rs", "a/x.rs"], false),
    (zut_crosses_other_crate, "a/x.rs", ["a/y.rs", "b/z.rs"], true),
    (zut_crosses_nested_crate, "a/x.rs", ["a/inner/y.rs"], true),
    (zut_crosses_from_no_unit, "a/x.rs", ["tools/y.rs"], true),
    (zut_crosses_into_no_unit, "tools/x.rs", ["b/y.rs"], true),
    (zut_crosses_both_no_unit, "tools/x.rs", ["scripts/y.rs"], false),
);

#[test]
fn zut_crosses_asks_each_file_once() {
    let asked = Cell::new(0);
    let counting = |file: &str| {
        asked.set(asked.get() + 1);
        unit_of(file)
    };
    assert!(!crosses_unit(&counting, "a/x.rs", ["a/y.rs", "a/y.rs", "a/x.rs", "a/y.rs"]));
    assert_eq!(asked.get(), 2);
}
