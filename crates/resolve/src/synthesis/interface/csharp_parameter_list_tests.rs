// codechi:test rit
//! `csharp_parameter_list` (4fdda779, override-parameters.ts:189-252).

use super::csharp_parameter_list::csharp_parameter_list;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn csharp_parameter_list_reads_the_list_after_the_name() {
    for (source, name, line, column, expected) in [
        (
            "    object Put(string key);",
            "Put",
            1,
            0,
            Some("string key"),
        ),
        (
            "[Obsolete(\"Put(int) is the one\")]\npublic object Put(String key) => null;",
            "Put",
            1,
            0,
            Some("String key"),
        ),
        (
            "public object Put(\n    Int32 index) => null;",
            "Put",
            1,
            0,
            Some("\n    Int32 index"),
        ),
        (
            "void ShowToast<TComponent>(ToastParameters parameters) where TComponent : IComponent;",
            "ShowToast",
            1,
            0,
            Some("ToastParameters parameters"),
        ),
        (
            "object IStore.Put(string key) => null;",
            "Put",
            1,
            0,
            Some("string key"),
        ),
        (
            "object Put(string s = \"a)b\", int n /* ) */);",
            "Put",
            1,
            0,
            Some("string s = \"   \", int n        "),
        ),
        (
            "object Put(string s = @\"a\"\")\", int n);",
            "Put",
            1,
            0,
            Some("string s = @\"    \", int n"),
        ),
        ("void @event(int x);", "event", 1, 0, Some("int x")),
        (
            "void RePut(int a); void Put(long b);",
            "Put",
            1,
            0,
            Some("long b"),
        ),
        (
            "public void Put(int a) { } void Put(long b);",
            "Put",
            1,
            27,
            Some("long b"),
        ),
        (
            "// Put(int) here\nobject Put(long x);",
            "Put",
            2,
            0,
            Some("long x"),
        ),
        ("int Put => 1;", "Put", 1, 0, None),
        ("object Put(string key);", "Put", 5, 0, None),
        ("object Put(string key;", "Put", 1, 0, None),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("A.cs", source);
        let mut method = node(
            "m",
            NodeKind::Method,
            name,
            name,
            "A.cs",
            Language::Csharp,
            line,
        );
        method.start_column = column;
        assert_eq!(
            csharp_parameter_list(&method, &ctx).as_deref(),
            expected,
            "{source}"
        );
    }
}
