// codechi:test zut
use super::binds_alias::binds_alias;

macro_rules! rows {
    ($(($test:ident, $line:expr, $name:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $test() { assert_eq!(binds_alias($line, $name), $expected); })+
    };
}

rows!(
    (zut_binds_alias_rust, "use crate::a::helper as h;", "helper", true),
    (zut_binds_alias_python, "from m import helper as h", "helper", true),
    (zut_binds_alias_plain, "use crate::a::helper;", "helper", false),
    (zut_binds_alias_other_name, "from m import other as h, helper", "helper", false),
    (zut_binds_alias_longer_name, "from m import helpers as h", "helper", false),
    (zut_binds_alias_word_after, "from m import helper asdf", "helper", false),
);
