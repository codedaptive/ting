// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_takes_no_arguments;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:1481-1484, 1596-1624.
#[test]
fn zut_vb_takes_no_arguments_reads_the_parameter_list() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "C.vb",
        "Sub NoParams\nSub Empty()\nSub Opt(Optional force As Boolean = False, ParamArray rest() As Object)\nSub Need(path As String)\nFunction Parse(Of T)(text As String) As T\nFunction Gen(Of T)() As T\nSub [Stop]()\nSub [Load](path As String)\nSub Attr(<Out> ByRef Optional x As Integer = 0)\nSub Cont( _\n    Optional a As Integer = 1)\nSub RunAll()\nSub Run(path As String)\nSub Mixed(Optional a As Integer = 1, b As String)\nSub Unclosed(x As Integer\nFunction Gen2(Of T As\n",
    );
    let rows = [
        ("NoParams", 1, true),
        ("Empty", 2, true),
        ("Opt", 3, true),
        ("need", 4, false),
        ("Parse", 5, false),
        ("Gen", 6, true),
        ("[Stop]", 7, true),
        ("Load", 8, false),
        ("Attr", 9, true),
        // A line continuation's `_` before a parameter is dropped.
        ("Cont", 10, true),
        // `Sub RunAll()` is not `Sub Run`: the head on the next line is.
        ("Run", 12, false),
        ("Mixed", 14, false),
        ("Unclosed", 15, true),
        ("Gen2", 16, true),
        ("Missing", 1, true),
    ];
    for (name, line, want) in rows {
        let n = vb(name, NodeKind::Method, name, &format!("C::{name}"), "C.vb", line, line);
        assert_eq!(vb_takes_no_arguments(&n, &ctx), want, "{name}");
    }
}
