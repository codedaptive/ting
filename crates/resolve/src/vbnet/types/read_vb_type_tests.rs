// codechi:test zit
use super::{read_vb_type, VbType};

fn named(name: &str) -> VbType {
    VbType { name: name.to_string(), ..VbType::default() }
}

fn with_args(name: &str, args: Vec<VbType>) -> VbType {
    VbType { args: Some(args), ..named(name) }
}

fn qualified(name: &str, qualifier: &[&str]) -> VbType {
    VbType { qualifier: Some(qualifier.iter().map(|q| q.to_string()).collect()), ..named(name) }
}

fn array(t: VbType) -> VbType {
    VbType { array: true, ..t }
}

// Fork vbnet-receivers.ts:143-169.
#[test]
fn zut_read_vb_type_reads_the_type_written_at_a_point() {
    let rows = [
        ("List(Of Foo)", 0, Some(with_args("List", vec![named("Foo")]))),
        ("String()", 0, Some(array(named("String")))),
        ("Integer?", 0, Some(named("Integer"))),
        ("Integer?()", 0, Some(array(named("Integer")))),
        ("T(,)", 0, Some(array(named("T")))),
        ("Global.A.B", 0, Some(qualified("B", &["a"]))),
        ("A.Global.B", 0, Some(qualified("B", &["a", "global"]))),
        ("System.Drawing.Point", 0, Some(qualified("Point", &["system", "drawing"]))),
        (
            "Dictionary(Of String, List(Of Foo))",
            0,
            Some(with_args("Dictionary", vec![named("String"), with_args("List", vec![named("Foo")])])),
        ),
        ("List(Of Foo)()", 0, Some(array(with_args("List", vec![named("Foo")])))),
        ("Func(Of 1)", 0, Some(with_args("Func", vec![named("?")]))),
        ("x As  T = 1", 4, Some(named("T"))),
        ("New", 0, None),
        ("of", 0, None),
        ("A.", 0, None),
        ("List(Of Foo", 0, None),
        ("123", 0, None),
        ("T", 9, None),
    ];
    for (text, at, want) in rows {
        assert_eq!(read_vb_type(text, at), want, "{text} at {at}");
    }
}
