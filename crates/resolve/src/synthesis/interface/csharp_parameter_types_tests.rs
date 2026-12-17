// codechi:test rit
//! `csharp_parameter_types` (4fdda779, override-parameters.ts:157-169, :278-301).

use super::csharp_parameter_types::csharp_parameter_types;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn csharp_parameter_types_reads_each_type_normalized() {
    let rows: [(&str, Option<&[&str]>); 14] = [
        ("object Put(string key);", Some(&["string"])),
        ("object Put(List<string> keys, double count);", Some(&["List<string>", "double"])),
        (
            "public object Put(System.Collections.Generic.List<String> keys, Double count = 1.0) => null;",
            Some(&["List<string>", "double"]),
        ),
        ("public void Put(ref int x) { }", Some(&["ref int"])),
        (
            "static void Put(this string s, params int[] xs, scoped ref Span<byte> b, out global::System.Int32 n, in DateTime d)",
            Some(&["string", "int[]", "ref Span<byte>", "out int", "in DateTime"]),
        ),
        ("void Put(readonly ref Point p)", Some(&["readonly ref Point"])),
        ("void Put([NotNull] string a, [Range(1, 2)] int b)", Some(&["string", "int"])),
        ("void Put()", Some(&[])),
        (
            "void Put(Dictionary<string, int> map, Func<int, bool> f = null)",
            Some(&["Dictionary<string,int>", "Func<int,bool>"]),
        ),
        ("void Put(string? name, int @class)", Some(&["string?", "int"])),
        ("void Put(Action<ToastSettings>? settings = null)", Some(&["Action<ToastSettings>?"])),
        ("void Put(Foo . Bar baz, UInt64 n)", Some(&["Bar", "ulong"])),
        ("void Put(string)", None),
        ("void Put(int 2x)", None),
    ];
    for (source, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file("A.cs", source);
        let method = node(
            "m",
            NodeKind::Method,
            "Put",
            "Put",
            "A.cs",
            Language::Csharp,
            1,
        );
        let expected =
            expected.map(|types| types.iter().map(ToString::to_string).collect::<Vec<_>>());
        assert_eq!(csharp_parameter_types(&method, &ctx), expected, "{source}");
    }
}
