// codechi:test rit
//! `cpp_implicit_receiver`: a bare call, a call on `this`, or neither (fork name-matcher.ts:18776-18812, 18973-18989).

use super::cpp_implicit_receiver::cpp_implicit_receiver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn zut_cpp_implicit_receiver_reads_how_the_call_is_written() {
    let mut failures = Vec::new();
    for (row, line, column, expected) in [
        ("bare", "  run(1);", 2, Some("bare")),
        ("bare, space before the arguments", "  run (1);", 2, Some("bare")),
        ("bare, template arguments", "  run<int, 3>(x);", 2, Some("bare")),
        ("column on this->", "  this->run(1);", 2, Some("this")),
        ("column past this->", "  this->run(1);", 8, Some("this")),
        ("column on (*this).", "  ( * this ) . run();", 2, Some("this")),
        ("column past (*this).", "  (*this).run();", 10, Some("this")),
        ("this->template", "  this->template run<int>();", 2, Some("this")),
        ("another object's call", "  obj.run();", 6, None),
        ("through a pointer", "  ptr->run();", 7, None),
        ("qualified", "  ns::run();", 6, None),
        ("a longer name ending in this", "  mythis->run();", 10, None),
        ("a call's (*this)", "  foo(*this).run();", 13, None),
        ("no argument list", "  run;", 2, None),
        ("unclosed template arguments", "  run < x;", 2, None),
        ("a longer name", "  runner(1);", 2, None),
        ("a member of this's member", "  this->p_->run();", 2, None),
        ("UTF-16 column after a wide character", "  s = \"é\"; run();", 11, Some("bare")),
        ("UTF-8 column after a wide character", "  s = \"é\"; run();", 12, Some("bare")),
        ("column inside a wide character", "  s = \"é\"; run();", 8, None),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.cpp", &format!("// head\n{line}\n"));
        let mut r = uref("caller", "run", EdgeKind::Calls.into(), "a.cpp", Language::Cpp, 2);
        r.column = column;
        let actual = cpp_implicit_receiver(&r, &ctx);
        if actual != expected {
            failures.push((row, expected, actual));
        }
    }
    assert!(failures.is_empty(), "failed rows (row, expected, actual): {failures:?}");
}
