// codechi:test rit
use super::dotnet_type_position_filter::dotnet_type_position_filter;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

// Fork name-matcher.ts:4594-4629: in a type position a property, method, enum member, field or constant is dropped
// and a type kept; anywhere else no filter applies. Each row's name is written at its first occurrence in the line.
#[test]
fn zut_dotnet_type_position_filter_drops_members_where_a_type_is_written() {
    let rows = [
        ("nullable property type", Language::Csharp, EdgeKind::References, "    public Type? Type { get; set; }", "Type", true),
        ("parameter type", Language::Csharp, EdgeKind::References, "void Map(Type sourceType, int x)", "Type", true),
        ("verbatim name", Language::Csharp, EdgeKind::TypeOf, "Type @class;", "Type", true),
        ("return type", Language::Csharp, EdgeKind::Returns, "internal CountdownTimer OnTick(int d)", "CountdownTimer", true),
        ("generic", Language::Csharp, EdgeKind::References, "List<int> xs;", "List", true),
        ("array", Language::Csharp, EdgeKind::References, "Foo[] xs;", "Foo", true),
        ("two-dimensional array", Language::Csharp, EdgeKind::References, "Foo[,] xs;", "Foo", true),
        ("generic argument", Language::Csharp, EdgeKind::References, "Dictionary<string, Type> d;", "Type", true),
        ("new", Language::Csharp, EdgeKind::References, "var m = new TypeMap(a);", "TypeMap", true),
        ("instantiation, line unread", Language::Csharp, EdgeKind::Instantiates, "", "TypeMap", true),
        ("pattern keyword after", Language::Csharp, EdgeKind::References, "if (x is Type when y)", "Type", false),
        ("member read", Language::Csharp, EdgeKind::References, "var s = Builder.Services;", "Builder", false),
        ("method group", Language::Csharp, EdgeKind::References, "app.MapGet(\"/x\", GetItems);", "GetItems", false),
        ("conditional access", Language::Csharp, EdgeKind::References, "var n = Foo?.Bar;", "Foo", false),
        ("comma outside a generic", Language::Csharp, EdgeKind::References, "Use(Foo, 1);", "Foo", false),
        ("a call", Language::Csharp, EdgeKind::Calls, "Type sourceType;", "Type", false),
        ("qualified name", Language::Csharp, EdgeKind::References, "N.Type t;", "N.Type", false),
        ("vb As", Language::Vbnet, EdgeKind::References, "Dim x As Foo", "Foo", true),
        ("vb Of", Language::Vbnet, EdgeKind::References, "Dim xs = New List(of Foo)", "Foo", true),
        ("vb value", Language::Vbnet, EdgeKind::References, "x = Foo", "Foo", false),
        ("java", Language::Java, EdgeKind::References, "Type sourceType;", "Type", false),
    ];
    let mut failures = Vec::new();
    for (label, language, kind, line, name, typed) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file("main", line);
        let mut r = uref("caller", name, kind.into(), "main", language, 1);
        r.column = line.find(name).unwrap_or(0) as u32;
        let filter = dotnet_type_position_filter(&r, &ctx, &ExactNameMemo::default());
        let keeps = |kind: NodeKind| filter.as_ref().is_none_or(|admits| admits(&node("n", kind, name, name, "o", language, 1)));
        let kept = [NodeKind::Property, NodeKind::Method, NodeKind::EnumMember, NodeKind::Field, NodeKind::Constant]
            .map(keeps);
        let expected = if typed { [false; 5] } else { [true; 5] };
        if kept != expected || !keeps(NodeKind::Class) {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "rows failed: {failures:?}");
}
