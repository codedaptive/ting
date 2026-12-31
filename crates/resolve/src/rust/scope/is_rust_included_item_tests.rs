// codechi:test rit
use super::is_rust_included_item::is_rust_included_item;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use crate::test_support::RustCaller;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);
const CONSTS: &str = "src/generated/frame_consts.rs";
const FRAME: &str = "src/generated/frame.rs";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_item_is_included_only_through_a_live_include_of_its_file_by_a_plain_literal() {
    let p = RustCaller {
        ctx: rust_project(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", "pub mod a; pub mod b; pub mod c; pub mod d; pub mod e; pub mod f; pub mod g; pub mod h; pub mod i; pub mod j; pub mod k; pub mod l; pub mod m; pub mod n;\n"),
            (CONSTS, "pub fn checksum(bytes: &[u8]) -> u8 { bytes[0] }\n"),
            (FRAME, "pub struct Frame;\nimpl Frame { pub fn checksum(&self) -> u8 { 0 } }\n"),
            ("src/generated/other.rs", "pub fn unrelated() {}\n"),
            ("src/a.rs", "include!(\"generated/frame_consts.rs\");\nfn f() { checksum(&[]); }\n"),
            ("src/b.rs", "// include!(\"generated/frame_consts.rs\");\nfn f() { checksum(&[]); }\n"),
            ("src/c.rs", "include!(\"generated/other.rs\");\nfn f() { checksum(&[]); }\n"),
            ("src/d.rs", "include!(concat!(\"generated/\", \"frame_consts.rs\"));\nfn f() { checksum(&[]); }\n"),
            ("src/e.rs", "include!(\"generated/frame.rs\");\nfn f() { checksum(&[]); }\n"),
            ("src/f.rs", "include!(\"../src/./generated/frame_consts.rs\");\nfn f() { checksum(&[]); }\n"),
            ("src/g.rs", "mod inner { include!(\"generated/frame_consts.rs\"); }\nfn f() { checksum(&[]); }\n"),
            ("src/h.rs", "mod inner {\ninclude!(\"generated/frame_consts.rs\");\nfn f() { checksum(&[]); }\n}\n"),
            ("src/i.rs", "fn x() {} // include!(\"generated/frame_consts.rs\");\nfn f() { checksum(&[]); }\n"),
            ("src/j.rs", "/*\ninclude!(\"generated/frame_consts.rs\");\n*/\nfn f() { checksum(&[]); }\n"),
            ("src/k.rs", "/* outer /* inner */ include!(\"generated/frame_consts.rs\"); */\nfn f() { checksum(&[]); }\n"),
            ("src/l.rs", "include!(\"generated/frame_consts.rs\"); // pastes the consts\nfn f() { checksum(&[]); }\n"),
            ("src/m.rs", "const S: &str = r#\"include!(\"generated/frame_consts.rs\")\"#;\nfn f() { checksum(&[]); }\n"),
            ("src/n.rs", "/* note */\ninclude!(\"generated/frame_consts.rs\");\nfn f() { checksum(&[]); }\n"),
        ]),
    };
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let consts = p.named(CONSTS, "checksum");
    // `Frame::checksum` given the qualified name a module-level item has, so only its kind tells it apart.
    let mut member = p.named(FRAME, "checksum");
    member.qualified_name = "checksum".into();
    member.kind = NodeKind::Method;
    let rows = [
        ("an item of an included file", "src/a.rs", 2, &consts, true),
        ("the include commented out", "src/b.rs", 2, &consts, false),
        ("an include naming another file", "src/c.rs", 2, &consts, false),
        ("an include of a concat! argument", "src/d.rs", 2, &consts, false),
        ("a member, not a module-level item", "src/e.rs", 2, &member, false),
        ("a path with `.` and `..` segments", "src/f.rs", 2, &consts, true),
        ("an include inside `mod inner`, the reference at file level", "src/g.rs", 2, &consts, false),
        ("an include and the reference both inside `mod inner`", "src/h.rs", 3, &consts, true),
        ("trailing line comment", "src/i.rs", 2, &consts, false),
        ("multiline block comment", "src/j.rs", 4, &consts, false),
        ("nested block comment", "src/k.rs", 2, &consts, false),
        ("live include before comment", "src/l.rs", 2, &consts, true),
        ("include in string", "src/m.rs", 2, &consts, false),
        ("live include after block comment", "src/n.rs", 3, &consts, true),
    ];
    for (case, file, line, candidate, expected) in rows {
        let r = uref("f", "checksum", CALLS, file, Language::Rust, line);
        assert_eq!(is_rust_included_item(candidate, &r, cx), expected, "{case}");
    }
}
