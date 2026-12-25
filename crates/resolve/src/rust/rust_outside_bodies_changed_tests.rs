// codechi:test zut
use super::rust_outside_bodies_changed;
use crate::definition_reach_tests::node;
use crate::DefinitionChange;
use ::shared::{Language, NodeKind};

#[test]
fn zut_rust_outside_bodies_changed() {
    let path = "src/lib.rs";
    let file = node(path, path, NodeKind::File, Language::Rust);
    let function = node(path, "f", NodeKind::Function, Language::Rust);
    let mut moved = function.clone();
    moved.id = "shifted".into();
    moved.start_line = 2;
    moved.end_line = 5;
    moved.updated_at = 123;
    let mut renamed = function.clone();
    renamed.qualified_name = "other::f".into();
    let initial = vec![file.clone(), function.clone()];
    let shifted = vec![moved, file.clone()];
    for (case, body) in [
        ("body impl", "fn f() { impl A for B {} }"),
        ("body trait", "fn f() { trait T {} }"),
        ("body struct", "fn f() { struct S; }"),
        ("body enum", "fn f() { enum E {} }"),
        ("body union", "fn f() { union U { n: u8 } }"),
        ("body type", "fn f() { type T = u8; }"),
        ("body mod", "fn f() { mod m {} }"),
        ("body macro_rules", "fn f() { macro_rules! m { () => {} } }"),
        ("body static", "fn f() { static N: u8 = 1; }"),
        ("body const", "fn f() { const N: u8 = 1; }"),
        ("body extern", "fn f() { extern crate core; }"),
        ("nested item", "fn f() { fn g() {} }"),
        ("body use", "fn f() {\nuse crate::a;\n}"),
        ("path call", "fn f() { Vec::tr_m(x); }"),
        ("turbofish call", "fn f() { Self::m::<u8>(x); }"),
        ("nested turbofish", "fn f() { Self::m::<Vec<u8>>(x); }"),
        ("callable turbofish", "fn f() { Self::m::<&dyn Fn() -> u8>(x); }"),
        ("unsafe impl string", "fn f() { log(\"start\nunsafe impl X for Y {\nend\"); }"),
        ("restricted impl string", "fn f() { log(\"start\npub(crate) impl Z {\nend\"); }"),
        ("trait string", "fn f() { log(\"start\ntrait T {\nend\"); }"),
        ("string header", "fn f() { log(\"start\n  impl Q {\nend\"); }"),
        ("comment header", "fn f() { /*\nfn x\n*/ }"),
    ] {
        for (direction, old, current) in [("added", "fn f() {}", body), ("removed", body, "fn f() {}")] {
            let change = DefinitionChange {
                path: path.into(),
                before: initial.clone(),
                after: initial.clone(),
                before_text: Some(old.into()),
            };
            assert!(rust_outside_bodies_changed(&change, current), "{case} {direction}");
        }
    }
    let different = vec![file.clone(), renamed];
    let empty = Vec::new();
    for (case, old, current, before, after, expected) in [
        ("body", Some("fn f() { 1 }"), "fn f() { if b { call(\"}\"); } }", &initial, &shifted, false),
        ("joined trait methods", Some("trait T {\n    fn m(&self);\n    fn n() {\n    }\n}"),
            "trait T {\n    fn m(&self); fn n() {\n    }\n}", &initial, &initial, true),
        ("between items", Some("fn f() {} fn g() {}"), "fn f() {}\nfn g() {}", &initial, &initial, true),
        ("inside body", Some("fn f() { call(); }"), "fn f() {\n    call(); }", &initial, &initial, false),
        ("multiline string", Some("fn f() { log(\"start\nold\"); }"),
            "fn f() { log(\"start\nnew\"); }", &initial, &initial, false),
        ("edited comment header", Some("fn f() { /*\nimpl Q {\n*/ }"),
            "fn f() { /*\nimpl R {\n*/ }", &initial, &initial, true),
        ("static lifetime", Some(r#"fn f() { let s: &'static str = "a"; }"#),
            r#"fn f() { let s: &'static str = "b"; }"#, &initial, &initial, false),
        ("comment", Some("fn f() {}"), "/* fn g() { */ fn f() {} // }", &initial, &initial, true),
        ("comment only", Some("fn f() {} // a"), "fn f() {} // b", &initial, &initial, true),
        ("spaces", Some("fn f(){}"), " fn  f ( )  {}", &initial, &initial, true),
        ("body spaces", Some("fn f() {\nlet x =1;\n}"), "fn f() {\nlet x = 1;\n}", &initial, &initial, false),
        ("added body lines", Some("fn f() { 1 }\nfn g() {}"),
            "fn f() {\n    let x = 2;\n    x\n}\nfn g() {}", &initial, &initial, false),
        ("field comment", Some("struct S {\n/* old */\n    f: T,\n}"),
            "struct S {\n/* new */\n    f: T,\n}", &initial, &initial, true),
        ("impl continuation", Some("impl D\n/* for A<u8> */ for W {\n}"),
            "impl D\n/* for B<u8> */ for W {\n}", &initial, &initial, true),
        ("comment qualifier", Some("impl S {\n/*\npub unsafe fn x\n*/\n    fn m() {}\n}"),
            "impl S {\n/*\npub fn x\n*/\n    fn m() {}\n}", &initial, &initial, true),
        ("comment between methods", Some("impl S {\n/*\nimpl Old for S {\n*/\n    fn f() {}\n}"),
            "impl S {\n/*\nimpl Old {\n*/\n    fn f() {}\n}", &initial, &initial, true),
        ("indented method", Some("impl S {\nfn f() {}\n}"),
            "impl S {\n    fn f() {}\n}", &initial, &initial, true),
        ("qualified header edit", Some("fn f() { /*\npub(crate) unsafe impl X for Y {\n*/ }"),
            "fn f() { /*\npub(crate) unsafe impl X for Z {\n*/ }", &initial, &initial, true),
        ("stop word suffix", Some("fn f() { /*\nfn x\n*/ }"),
            "fn f() { /*\nfn y\n*/ }", &initial, &initial, true),
        ("signature", Some("fn f(x: T) {}"), "fn f(x: U) {}", &initial, &initial, true),
        ("impl", Some("impl T { fn f() {} }"), "impl U { fn f() {} }", &initial, &initial, true),
        ("field", Some("struct S { f: T }"), "struct S { f: U }", &initial, &initial, true),
        ("use", Some(""), "use crate::a;", &initial, &initial, true),
        ("mod", Some(""), "mod a;", &initial, &initial, true),
        ("attribute", Some("#[cfg(a)] fn f() {}"), "#[cfg(b)] fn f() {}", &initial, &initial, true),
        ("macro", Some("macro_rules! m { () => { fn f() { a } } }"), "macro_rules! m { () => { fn f() { b } } }", &initial, &initial, true),
        ("path", Some(r#"#[path = "impls/one.rs"] mod m;"#), r#"#[path = "impls/two.rs"] mod m;"#, &initial, &initial, true),
        ("include", Some(r#"include!("a.rs");"#), r#"include!("b.rs");"#, &initial, &initial, true),
        ("string const", Some(r#"const S: &str = "a b";"#), r#"const S: &str = "a  b";"#, &initial, &initial, true),
        ("body string", Some(r#"fn f() { log("impl }"); }"#), r#"fn f() { log("other"); }"#, &initial, &initial, false),
        ("char const", Some("const C: char = 'a';"), "const C: char = 'b';", &initial, &initial, true),
        ("lifetime", Some("fn f<'a>(x: &'a str) {}"), "fn f<'a>(x: & 'a str) { call(x); }", &initial, &initial, true),
        ("body deref", Some("fn f() { impl Deref for S { type Target = A; } }"),
            "fn f() { impl Deref for S { type Target = B; } }", &initial, &initial, true),
        ("statements", Some("fn f() { let x = a(); }"), "fn f() { let x = b(); }", &initial, &initial, false),
        ("node metadata", Some("fn f() {}"), "fn f() {}", &initial, &different, true),
        ("missing text", None, "", &initial, &initial, true),
        ("added", None, "fn f() {}", &empty, &initial, true),
        ("removed", Some("fn f() {}"), "", &initial, &empty, true),
        ("pointer", Some("struct S { f: fn(), x: T }"), "struct S { f: fn(), x: U }", &initial, &initial, true),
        ("declaration", Some("trait A { fn f(); const N: T; }"), "trait A { fn f(); const N: U; }", &initial, &initial, true),
    ] {
        let change = DefinitionChange {
            path: path.into(),
            before: before.clone(),
            after: after.clone(),
            before_text: old.map(str::to_owned),
        };
        assert_eq!(rust_outside_bodies_changed(&change, current), expected, "{case}");
    }
}
