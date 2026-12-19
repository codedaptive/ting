// codechi:test zut
use super::rust_reads::rust_reads;

#[test]
fn rust_reads_cases() {
    for (text, expected) in [
        ("use std::env::{self, var}; var(k)", true),
        ("use std::env::var; fn var() {} x.var(k); x::var(k)", false),
        ("use std::env::vars as all; vars()", false),
        (r##"env :: var_os ( r#"CARGO_HOME"# )"##, false),
        (r#"option_env! [ "CARGO_X" ]"#, false),
        ("env!{key}", true),
    ] {
        assert_eq!(rust_reads(text), expected, "{text:?}");
    }
}
