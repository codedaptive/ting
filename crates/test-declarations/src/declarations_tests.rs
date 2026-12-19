// codechi:test zut
use crate::{declarations, Syntax};

#[test]
fn rust_declarations() {
    for (case, text, expected) in [
        (
            "file order, module, filter, line of the name",
            "fn y() {} fn other() {}\nmod tests { fn /* gap */\n x() {} }\nfn y() {}",
            vec![("y", 1, None), ("x", 3, None), ("y", 4, None)],
        ),
        (
            "trait and implementations",
            "trait A<T>: B { fn x(); }\nimpl A<u8> for Foo { fn x() {} }\nimpl Foo { fn y() {} }",
            vec![
                ("x", 1, Some("A")),
                ("x", 2, Some("Foo")),
                ("y", 3, Some("Foo")),
            ],
        ),
        (
            "self type, path, generics, bounds, references and lifetimes",
            "impl<T: Clone> fmt::Display for crate::a::Foo<T> where T: X { fn x() {} }\n\
             impl<'a> T for &'a mut dyn a::Bar<B<C>> { fn y() {} }",
            vec![("x", 1, Some("Foo")), ("y", 2, Some("Bar"))],
        ),
        (
            "innermost and restored owner through non-owner blocks",
            "impl A { fn other() { impl B { fn x() {} } fn y() {} } } fn x() {}",
            vec![("x", 1, Some("B")), ("y", 1, Some("A")), ("x", 1, None)],
        ),
        (
            "comments and escaped and raw literals",
            r###"impl A { // fn x() }
/* /* nested */ fn y() } */
const S: &str = "\" fn x() }";
const R: &str = r#"fn x() { " } }"#;
const B: &[u8] = br##" "# fn y() }"##;
const C: &CStr = cr"fn y() }";
fn y() {} }"###,
            vec![("y", 7, Some("A"))],
        ),
        (
            "chars, byte and C strings, lifetimes",
            r#"impl<'a> A<'a> { fn other(x: &'a str) {
let _ = ('}', '\'', '\u{7b}', b'}', b"fn y()", c"fn x()", '{');
} fn x() {} } fn y() {}"#,
            vec![("x", 3, Some("A")), ("y", 3, None)],
        ),
        (
            "raw names, word boundaries and fn pointer",
            "type F = fn(x: u8); notfn x(); r#fn y(); impl r#type { fn r#default() {} }",
            vec![("default", 1, Some("type"))],
        ),
        (
            "semicolon and block inside an impl header",
            "impl<const N: usize> Foo<[u8; N]> { fn x() {} }\nimpl Foo<{ 3 }> { fn y() {} }",
            vec![("x", 1, Some("Foo")), ("y", 2, Some("Foo"))],
        ),
        (
            "impl Trait in a parameter type is not an owner",
            "fn helper(w: &mut impl Write) { fn x() {} }\nfn g<'a>(a: &'a impl A) { fn y() {} }",
            vec![("x", 1, None), ("y", 2, None)],
        ),
    ] {
        check(case, text, Syntax::Rust, &expected);
    }
}

#[test]
fn swift_declarations() {
    for (case, text, expected) in [
        (
            "class methods, nested type and free function",
            "class C { class func x() {}\nstruct S { func y() {} }\n\
             class override func x() {} }\nfunc other() {} func\ny() {}",
            vec![
                ("x", 1, Some("C")),
                ("y", 2, Some("S")),
                ("x", 3, Some("C")),
                ("y", 5, None),
            ],
        ),
        (
            "enum, actor, extension, generic struct",
            "enum E { func y() {} }\nactor A { func x() {} }\n\
             extension Foo.Bar<T>: P where T: Q { func x() {} }\nstruct S<T>: P { func y() {} }",
            vec![
                ("y", 1, Some("E")),
                ("x", 2, Some("A")),
                ("x", 3, Some("Bar")),
                ("y", 4, Some("S")),
            ],
        ),
        (
            "nested comments, multiline and raw strings, interpolation",
            r###"class C { // func x() }
/* /* nested */ func y() } */
let a = """
func x() {
"""
let b = #" " func y() }"#
let c = "\(f("}"))"
let d = ##"\##(f("func x() }"))"##
let e = #"""
func y() }
"""#
func y() {} } func x() {}"###,
            vec![("y", 12, Some("C")), ("x", 12, None)],
        ),
        (
            "protocol, backticks, operators and word boundaries",
            "protocol P { func `default`() } func ==() {} notfunc x() {}",
            vec![("default", 1, None)],
        ),
        (
            "actor as a name or a label is not an owner",
            "func run(actor: Actor) { func x() {} }\nfunc g(_ a: Int, actor b: B) { func y() {} }\n\
             class C { func f() { let actor = Worker()\nif true { func x() {} } } }",
            vec![("x", 1, None), ("y", 2, None), ("x", 4, Some("C"))],
        ),
    ] {
        check(case, text, Syntax::Swift, &expected);
    }
}

fn check(case: &str, text: &str, syntax: Syntax, expected: &[(&str, usize, Option<&str>)]) {
    let found = declarations(text, syntax, &["x", "y", "default", "=="]);
    let actual: Vec<_> = found
        .iter()
        .map(|d| (d.name.as_str(), d.line, d.owner.as_deref()))
        .collect();
    assert_eq!(actual, expected, "{case}");
}
