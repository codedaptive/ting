// codechi:test zut
use super::use_kind;

macro_rules! rows {
    ($(($test:ident, $edge:expr, $by_test:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $test() { assert_eq!(use_kind($edge, $by_test), $expected); })+
    };
}

rows!(
    (zut_use_calls, "calls", false, "call"),
    (zut_use_instantiates, "instantiates", false, "call"),
    (zut_use_references, "references", false, "reference"),
    (zut_use_imports, "imports", false, "reference"),
    (zut_use_extends, "extends", false, "reference"),
    (zut_use_implements, "implements", false, "reference"),
    (zut_use_test_call, "calls", true, "test"),
);
