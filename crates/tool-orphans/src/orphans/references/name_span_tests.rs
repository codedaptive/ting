// codechi:test zut
use super::name_span;

macro_rules! rows {
    ($(($test:ident, $line:expr, $name:expr, $from:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $test() { assert_eq!(name_span($line, $name, $from), $expected); })+
    };
}

rows!(
    (zut_name_span_path, "a::b::name()", "name", 0, Some((6, 10))),
    (zut_name_span_receiver, "obj.name(x)", "name", 0, Some((4, 8))),
    (zut_name_span_unicode, "let é = name;", "name", 0, Some((8, 12))),
    (zut_name_span_identifier, "rename(name)", "name", 0, Some((7, 11))),
    (zut_name_span_missing, "other()", "name", 0, None),
    (zut_name_span_from, "name + name", "name", 1, Some((7, 11))),
);
