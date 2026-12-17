mod support;
use support::facts;

#[test]
fn variants_and_methods_keep_their_identity() {
    let src = "fn is_member_owner_kind(kind: NodeKind) -> bool {
        matches!(kind, NodeKind::Class | NodeKind::Struct | NodeKind::Interface | NodeKind::Trait |
          NodeKind::Protocol | NodeKind::Enum | NodeKind::Union | NodeKind::Module)
    }
    fn is_object_literal_language(language: Language) -> bool {
        matches!(language, Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx |
          Language::Arkts | Language::Vue | Language::Svelte | Language::Astro)
    }
    fn a(xs: Vec<i32>) { xs.into_iter().filter(|x| *x > 0).map(|x| x + 1).collect() }
    fn b(ys: Vec<i32>) { ys.into_iter().filter(|y| *y > 0).map(|y| y + 1).count() }";
    let (_, rows) = facts(
        src,
        false,
        &[
            (1, "is_member_owner_kind"),
            (5, "is_object_literal_language"),
            (9, "a"),
            (10, "b"),
        ],
    );
    for pair in rows.chunks_exact(2) {
        let a = pair[0].body.as_ref().unwrap();
        let b = pair[1].body.as_ref().unwrap();
        assert!(a.1 >= 25 && a.1 == b.1);
        assert_ne!(a.0, b.0);
    }
}

#[test]
fn lexical_names() {
    for (py, a, b) in [
        (
            false,
            "fn a(xs: X) { let f = |x| x + 1; for i in xs { log!(f(i)); } }",
            "fn b(ys: X) { let g = |y| y + 1; for j in ys { log!(g(j)); } }",
        ),
        (
            true,
            "def a(xs: X):\n f = lambda x: x + 1\n for i in xs: save(f(i))",
            "def b(ys: X):\n g = lambda y: y + 1\n for j in ys: save(g(j))",
        ),
    ] {
        let one = facts(a, py, &[(1, "a")]).1;
        let two = facts(b, py, &[(1, "b")]).1;
        assert_eq!(one[0].body, two[0].body);
    }
    for (py, a, b) in [
        (true, "def a():\n global x\n x = 1", "def b():\n global y\n y = 1"),
        (false, "fn a(x:T){ T { x } }", "fn b(y:T){ T { y } }"),
        (
            false,
            "fn a(x:T){ match x { Red => 1, _ => 2 } }",
            "fn b(y:T){ match y { Blue => 1, _ => 2 } }",
        ),
        (true, "def a(x): return x.x", "def b(y): return y.y"),
        (true, "def a(x): return load(x)", "def b(y): return save(y)"),
        (false, "fn a(x: T) { x!(x) }", "fn b(y: T) { y!(y) }"),
        (false, "fn a(x: T) { x::read(x) }", "fn b(y: T) { y::read(y) }"),
        (false, "fn a(x: T) { {let y = x;} y }", "fn b(x: T) { {let z = x;} z }"),
        (false, "fn a(x: T,y:T) { f(x,y) }", "fn b(x:T,y:T) { f(y,x) }"),
    ] {
        assert_ne!(facts(a, py, &[(1, "a")]).1[0].body, facts(b, py, &[(1, "b")]).1[0].body);
    }
}

#[test]
fn only_returned_calls_forward() {
    for (py, src, expected) in [
        (true, "def a(x): return run(x)", Some(1)),
        (true, "def a(x): run(x)", None),
        (true, "def a(x): alert(); return run(x)", None),
        (true, "def a(x): return run(check(x))", None),
        (false, "pub fn a(x:T)->T { /* pass */ c::run(x) }", Some(1)),
        (false, "pub fn a(x:T)->T {\n return run(x); }", Some(2)),
        (false, "pub fn a(x:T) { run(x); }", None),
        (false, "pub fn a(x:T)->T { record(x); run(x) }", None),
        (false, "pub fn a(x:T)->T { read_counter(x, OTHER_KEY) }", None),
        (false, "pub fn a(x:T)->T { run(x).unwrap() }", None),
    ] {
        let row = facts(src, py, &[(1, "a")]).1.pop().unwrap();
        assert_eq!(row.forwarded, expected, "{src}");
        assert_eq!(row.version, shared_model::facts::FUNCTION_FACTS_VERSION);
    }
}
