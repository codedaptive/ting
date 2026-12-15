mod support;
use support::facts;

#[test]
fn bodies() {
    let (_, rows) = facts(
        "pub fn f(x:i32){ g(x,x); }\npub(crate) fn h(y:i32) { g(y, y); }\nfn i(y:i32,z:i32){g(y,z);}",
        false,
        &[(1, "f"), (2, "h"), (3, "i")],
    );
    assert!(rows[0].public && !rows[1].public);
    assert_eq!(rows[0].body, rows[1].body);
    assert_eq!(rows[0].body.as_ref().unwrap().1, 9);
    assert_ne!(rows[0].body, rows[2].body);
    let (_, py) = facts(
        "def f(): return 'a b'\ndef g(): return 'ab'\nclass A:\n def h(self): pass",
        true,
        &[(1, "f"), (2, "g"), (4, "h")],
    );
    assert_ne!(py[0].body, py[1].body);
    assert!(py[0].public && !py[2].public);
    let (_, declarations) = facts("trait A { fn run(&self); }", false, &[(1, "run")]);
    assert!(declarations[0].body.is_none());
    let (types, _) = facts("pub struct Api; pub(crate) enum Hidden {}", false, &[]);
    assert_eq!(types.public_types, ["Api".to_owned()].into());
}

#[test]
fn paths_and_local_imports() {
    let (s,_)=facts("ROOT=Path(__file__).parent\nsys.path.insert(0,str(ROOT / 'lib'))\nsys.path.insert(0,str(BASE / 'x'))\nsys.path.insert(0,sys.argv[1])\ndef f():\n import hidden",true,&[]);
    assert_eq!(s.roots, [(2, "p/lib".into())]);
    assert_eq!(s.symbolic, [(3, "BASE".into(), "x".into())]);
    assert_eq!(s.unknown, [4]);
    assert_eq!(s.imports, [(6, "import hidden".into(), false)]);
}

#[test]
fn effects() {
    let (s, _) = facts(
        "import subprocess as sp\n# open()\ns='open()'\nsp.run(cmd)\nobj.open()",
        true,
        &[],
    );
    assert_eq!(s.effects, [(4, "subprocess.run".into())]);
    let (s,items)=facts("use std::fs::File; pub mod a; fn read(){File::open(p); fake::open();}\n#[cfg(test)] mod tests {fn f(){std::fs::read(p);}}",false,&[(2,"f")]);
    assert_eq!(s.effects, [(1, "std::fs::File::open".into())]);
    assert_eq!(s.modules, ["a"]);
    assert!(items[0].test && !items[0].public);
}

#[test]
fn clone_boundary_uses_real_tokens() {
    let (_, rows) = facts(
        "fn a() { None }\nfn b() { f();f();f();f();f();x; }\nfn c() { g();g();g();g();g();g() }",
        false,
        &[(1, "a"), (2, "b"), (3, "c")],
    );
    let counts: Vec<_> = rows.iter().map(|r| r.body.as_ref().unwrap().1).collect();
    assert_eq!(counts, [3, 24, 25]);
}

#[test]
fn missing_file() {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    let tree = parser.parse("pub fn f() {}", None).unwrap();
    let mut result = shared_model::ExtractionResult::default();
    extract_unit_facts::record(&mut result, tree.root_node(), |_| panic!("unexpected text read"));
    assert_eq!(result, shared_model::ExtractionResult::default());
}
