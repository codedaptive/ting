use super::type_name_position::type_name_position;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn type_name_position_counts_utf16_units_from_the_call_start() {
    let mut o = uref("caller", "A.B.c", EdgeKind::Calls.into(), "src", Language::Swift, 2);
    o.column = 2;
    for (written, separator, source, column) in [
        ("Limits", "::", Some("Limits::new()"), 2),
        ("crate::limits::Limits", "::", Some("crate::limits::Limits::new()"), 17),
        ("A.B", ".", Some("A.B.c()"), 4),
        ("crate::m::T", "::", Some("crate :: m :: T::f()"), 16),
        ("𐐀.B", ".", Some("𐐀.\tB.c()"), 6),
        ("A.B", ".", Some("A.Beta.c()"), 2),
        ("A.B", ".", Some("A.\nB.c()"), 2),
        ("A.B", ".", Some("A./*gap*/B.c()"), 2),
        ("m::T", "::", Some("m::<U>::T::f()"), 2),
        ("A.B", ".", None, 2),
    ] {
        let mut ctx = MemoryContext::default();
        if let Some(call) = source {
            ctx.add_file("src", &format!("\n  {call}"));
        }
        assert_eq!(type_name_position(&o, written, separator, &ctx), (2, column), "{source:?}");
    }
}
