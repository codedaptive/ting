// codechi:test rit
//! `cpp_call_arguments`: a call's arguments as written, comments blanked.

use super::cpp_call_arguments::cpp_call_arguments;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

const TEXT: &str = "  program.parse_args(argc, argv);\n  program.parse_args({\"test\"} /* one, */);\n  program.parse_args();\n  program.parse_args;";

#[test]
fn zut_cpp_call_arguments() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.cpp", TEXT);
    let mut failures = Vec::new();
    for (row, file, line, want) in [
        ("two arguments", "main.cpp", 1, Some(vec!["argc", "argv"])),
        ("a braced list, its comment blanked", "main.cpp", 2, Some(vec![r#"{"test"}"#])),
        ("no arguments", "main.cpp", 3, Some(vec![])),
        ("no list on its line or after", "main.cpp", 4, None),
        ("an unreadable file", "none.cpp", 1, None),
    ] {
        let mut r = uref("main", "program.parse_args", EdgeKind::Calls.into(), file, Language::Cpp, line);
        r.column = 2;
        let got = cpp_call_arguments(&r, "parse_args", &ctx);
        let want: Option<Vec<String>> = want.map(|w| w.into_iter().map(str::to_owned).collect());
        if got != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
