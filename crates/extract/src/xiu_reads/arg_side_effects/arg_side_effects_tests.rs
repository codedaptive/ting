// codechi:test zit
//! Tests for `arg_side_effects`.

use crate::xiu_reads::{arg_side_effects, ArgSideEffectsAnswer::*, CallPosition};
use ::shared::Language::{Go, Python, Rust};

#[test]
fn arg_side_effects_classifies_each_call_argument() {
    // Positions are (one-based line, zero-based UTF-16 start, end).
    let rows = [
        ("rust number", Rust, "fn main(){f(42);}", (1, 10, 11), Args(vec![false])),
        ("rust string", Rust, "fn main(){f(\"text\");}", (1, 10, 11), Args(vec![false])),
        ("rust char", Rust, "fn main(){f('a');}", (1, 10, 11), Args(vec![false])),
        ("rust bool", Rust, "fn main(){f(true);}", (1, 10, 11), Args(vec![false])),
        ("rust unit", Rust, "fn main(){f(());}", (1, 10, 11), Args(vec![false])),
        ("rust name", Rust, "fn main(){f(x);}", (1, 10, 11), Args(vec![false])),
        ("rust self", Rust, "fn main(){f(self);}", (1, 10, 11), Args(vec![false])),
        ("rust path", Rust, "fn main(){f(a::b);}", (1, 10, 11), Args(vec![false])),
        ("rust field", Rust, "fn main(){f(x.y);}", (1, 10, 11), Args(vec![false])),
        ("rust index", Rust, "fn main(){f(x[i]);}", (1, 10, 11), Args(vec![false])),
        ("rust borrow", Rust, "fn main(){f(&x);}", (1, 10, 11), Args(vec![false])),
        ("rust mutable borrow", Rust, "fn main(){f(&mut x);}", (1, 10, 11), Args(vec![false])),
        ("rust unary", Rust, "fn main(){f(-x);}", (1, 10, 11), Args(vec![false])),
        ("rust binary", Rust, "fn main(){f(x + y);}", (1, 10, 11), Args(vec![false])),
        ("rust comparison", Rust, "fn main(){f(x < y);}", (1, 10, 11), Args(vec![false])),
        ("rust cast", Rust, "fn main(){f(x as u64);}", (1, 10, 11), Args(vec![false])),
        ("rust range", Rust, "fn main(){f(x..y);}", (1, 10, 11), Args(vec![false])),
        ("rust parentheses", Rust, "fn main(){f((x));}", (1, 10, 11), Args(vec![false])),
        ("rust call", Rust, "fn main(){f(g());}", (1, 10, 11), Args(vec![true])),
        ("rust method argument", Rust, "fn main(){f(x.g());}", (1, 10, 11), Args(vec![true])),
        ("rust macro argument", Rust, "fn main(){f(vec![x]);}", (1, 10, 11), Args(vec![true])),
        ("rust await", Rust, "fn main(){f(x.await);}", (1, 10, 11), Args(vec![true])),
        ("rust assignment", Rust, "fn main(){f(x = 1);}", (1, 10, 11), Args(vec![true])),
        ("rust yield", Rust, "fn main(){f(yield x);}", (1, 10, 11), Args(vec![true])),
        ("rust closure", Rust, "fn main(){f(|x| x);}", (1, 10, 11), Args(vec![true])),
        ("rust try", Rust, "fn main(){f(x?);}", (1, 10, 11), Args(vec![true])),
        ("rust tuple", Rust, "fn main(){f((a, b));}", (1, 10, 11), Args(vec![true])),
        ("rust array", Rust, "fn main(){f([a]);}", (1, 10, 11), Args(vec![true])),
        ("rust struct", Rust, "fn main(){f(S { x: 1 });}", (1, 10, 11), Args(vec![true])),
        ("rust block", Rust, "fn main(){f({ x });}", (1, 10, 11), Args(vec![true])),
        ("rust operator over call", Rust, "fn main(){f(-g());}", (1, 10, 11), Args(vec![true])),
        ("rust index with call", Rust, "fn main(){f(x[g()]);}", (1, 10, 11), Args(vec![true])),
        ("rust mixed", Rust, "fn main(){f(1, g(), &x);}", (1, 10, 11), Args(vec![false, true, false])),
        ("rust empty", Rust, "fn main(){f();}", (1, 10, 11), Args(vec![])),
        // An argument list holding a parse error (ERROR or MISSING) cannot be read: one flag, true.
        ("rust missing operand", Rust, "fn main(){f(1 +);}", (1, 10, 11), Args(vec![true])),
        ("rust stray token", Rust, "fn main(){f(1, @);}", (1, 10, 11), Args(vec![true])),
        ("rust unclosed list", Rust, "fn main(){let a = f(x;}", (1, 18, 19), Args(vec![true])),
        // A parse error between the called name and its argument list: the list as written cannot be read.
        ("rust error before list", Rust, "fn main(){f::(x);}", (1, 10, 11), Args(vec![true])),
        ("rust inner call", Rust, "fn main(){f(g(x));}", (1, 12, 13), Args(vec![false])),
        ("rust method position", Rust, "fn main(){obj.f(x);}", (1, 14, 15), Args(vec![false])),
        ("rust path position", Rust, "fn main(){a::b::f(x);}", (1, 16, 17), Args(vec![false])),
        ("rust turbofish position", Rust, "fn main(){f::<T>(x);}", (1, 10, 11), Args(vec![false])),
        // The emoji occupies two UTF-16 units but four UTF-8 bytes; f starts at unit 15.
        ("rust utf16", Rust, "fn main(){\"😀\";f(x);}", (1, 15, 16), Args(vec![false])),
        ("rust no call", Rust, "fn main(){let x = 1;}", (1, 14, 15), NoCall),
        ("rust macro is not a call", Rust, "fn main(){f!(x);}", (1, 10, 11), NoCall),
        ("python number", Python, "f(42)", (1, 0, 1), Args(vec![false])),
        ("python string", Python, "f('text')", (1, 0, 1), Args(vec![false])),
        ("python bool", Python, "f(True, False)", (1, 0, 1), Args(vec![false, false])),
        ("python none", Python, "f(None)", (1, 0, 1), Args(vec![false])),
        ("python ellipsis", Python, "f(...)", (1, 0, 1), Args(vec![false])),
        ("python name", Python, "f(x)", (1, 0, 1), Args(vec![false])),
        ("python attribute", Python, "f(x.y)", (1, 0, 1), Args(vec![false])),
        ("python subscript", Python, "f(x[i])", (1, 0, 1), Args(vec![false])),
        ("python unary", Python, "f(-x)", (1, 0, 1), Args(vec![false])),
        ("python binary", Python, "f(x + y)", (1, 0, 1), Args(vec![false])),
        ("python comparison", Python, "f(x < y)", (1, 0, 1), Args(vec![false])),
        ("python not", Python, "f(not x)", (1, 0, 1), Args(vec![false])),
        ("python and or", Python, "f(x and y or z)", (1, 0, 1), Args(vec![false])),
        ("python parentheses", Python, "f((x))", (1, 0, 1), Args(vec![false])),
        ("python pure f-string", Python, "f(f'{x + 1}')", (1, 0, 1), Args(vec![false])),
        ("python impure f-string", Python, "f(f'{g()}')", (1, 0, 1), Args(vec![true])),
        ("python call", Python, "f(g())", (1, 0, 1), Args(vec![true])),
        ("python method argument", Python, "f(x.g())", (1, 0, 1), Args(vec![true])),
        ("python await", Python, "async def t():\n    f(await x)", (2, 4, 5), Args(vec![true])),
        ("python walrus", Python, "f((x := 1))", (1, 0, 1), Args(vec![true])),
        ("python yield", Python, "def t():\n    f((yield x))", (2, 4, 5), Args(vec![true])),
        ("python lambda", Python, "f(lambda x: x)", (1, 0, 1), Args(vec![true])),
        ("python tuple", Python, "f((a, b))", (1, 0, 1), Args(vec![true])),
        ("python list", Python, "f([a])", (1, 0, 1), Args(vec![true])),
        ("python comprehension", Python, "f([x for x in xs])", (1, 0, 1), Args(vec![true])),
        ("python operator over call", Python, "f(-g())", (1, 0, 1), Args(vec![true])),
        ("python subscript with call", Python, "f(x[g()])", (1, 0, 1), Args(vec![true])),
        ("python keywords", Python, "f(a=x, b=g())", (1, 0, 1), Args(vec![false, true])),
        ("python unpack", Python, "f(*xs, **kw)", (1, 0, 1), Args(vec![false, false])),
        ("python impure unpack", Python, "f(*g(), **h())", (1, 0, 1), Args(vec![true, true])),
        ("python mixed", Python, "f(1, g(), x)", (1, 0, 1), Args(vec![false, true, false])),
        ("python empty", Python, "f()", (1, 0, 1), Args(vec![])),
        ("python broken operator", Python, "f(1 +)", (1, 0, 1), Args(vec![true])),
        ("python broken keyword", Python, "f(x=)", (1, 0, 1), Args(vec![true])),
        ("python generator missing iterable", Python, "f(x for x in)", (1, 0, 1), Args(vec![true])),
        ("python generator broken filter", Python, "f(x for x in xs if)", (1, 0, 1), Args(vec![true])),
        ("python error before list", Python, "f$(x)", (1, 0, 1), Args(vec![true])),
        ("python inner call", Python, "f(g(x))", (1, 2, 3), Args(vec![false])),
        ("python method position", Python, "obj.f(x)", (1, 4, 5), Args(vec![false])),
        ("python path position", Python, "a.b.f(x)", (1, 4, 5), Args(vec![false])),
        // é is one UTF-16 unit but two UTF-8 bytes; f starts at unit 5.
        ("python utf16", Python, "'é'; f(x)", (1, 5, 6), Args(vec![false])),
        ("python no call", Python, "x = 1", (1, 0, 1), NoCall),
        ("python wrong column", Python, "f(x)", (1, 2, 3), NoCall),
        ("go unsupported", Go, "f(x)", (1, 0, 1), Unsupported),
    ];

    let mut failed = Vec::new();
    for (name, language, content, (line, col, end_col), expected) in rows {
        let answer = std::panic::catch_unwind(|| {
            arg_side_effects(content, language, CallPosition { line, col, end_col })
        });
        match answer {
            Ok(answer) if answer == expected => {}
            Ok(answer) => failed.push(format!("{name}: expected {expected:?}, got {answer:?}")),
            Err(_) => failed.push(format!("{name}: panicked; expected {expected:?}")),
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
