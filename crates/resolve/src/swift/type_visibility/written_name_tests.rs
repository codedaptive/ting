// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

const SRC: &str = "let x: Build.Id = y
let m = API.PackageController.Model()
let z: Id = y
let w: Box<Int>.Id = y
";

fn written(name: &str, line: u32, column: u32) -> String {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.swift", SRC);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let mut r = uref(
        "f",
        name,
        EdgeKind::References.into(),
        "A.swift",
        Language::Swift,
        line,
    );
    r.column = column;
    t.written_name(&r)
}

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_written_names_keep_boundaries_and_distinct_patterns() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("A.swift", "Pkg.FooBar() // Pkg.Foo\nPkg.Fooé()\nPkg.Second()\nPkg.aab()\n");
        let memo = SwiftMemo::default();
        let types = SwiftTypes::new(&ctx, &memo);
        let mut r = uref("f", "Foo", EdgeKind::References.into(), "A.swift", Language::Swift, 1);
        r.column = 0;
        assert_eq!(types.written_name(&r), "Foo");
        r.line = 2;
        assert_eq!(types.written_name(&r), "Pkg.Foo");
        r.line = 3;
        r.reference_name = "Second".into();
        assert_eq!(types.written_name(&r), "Pkg.Second");
        r.line = 4;
        r.reference_name = "a+b".into();
        assert_eq!(types.written_name(&r), "a+b");
    }
}

#[test]
fn an_annotations_qualifier_is_read_back_before_its_column() {
    assert_eq!(written("Id", 1, 13), "Build.Id");
    assert_eq!(written("Id", 3, 7), "Id");
    assert_eq!(written("Id", 4, 16), "Box.Id");
}

#[test]
fn a_constructions_chain_is_read_from_its_column_on() {
    assert_eq!(written("Model", 2, 8), "API.PackageController.Model");
}

#[test]
fn a_dotted_name_or_an_unreadable_line_is_kept() {
    assert_eq!(written("A.B", 1, 0), "A.B");
    assert_eq!(written("Id", 99, 0), "Id");
}
