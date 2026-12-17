// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal};
use super::pascal_reference_rows_tests_support::{reference_rows, sorted};
use super::pascal_test_extractor_tests_support::extract;

// The fork dist's extractFromSource (tree-sitter.ts:9677-9697): a head the routine declares with a class is written
// as it (`:TPanel`); one declared as an array or a routine type records nothing; a chain through an index records
// nothing; in a `with` body only `Self` and typed heads are recorded.
#[test]
fn chains_are_recorded_as_the_fork_records_them() {
    let source = "unit Test;\ninterface\nimplementation\nprocedure Run;\n\
                  var Pnl: TPanel; Arr: array of Integer; Cb: procedure of object;\nbegin\n  FPanel.Series.Clear(1);\n  \
                  Pnl.Series.Clear(1);\n  Arr.Series.Clear(1);\n  Cb.Series.Clear(1);\n  Items[0].Series.Clear(1);\n  \
                  X := A(1).B.C;\n  X := TList<Integer>.Create.Count;\n  Client.New.BaseURL(1);\n  with Obj do\n  begin\n    \
                  FPanel.Series.Clear(1);\n    Self.Panel.Clear(1);\n    Pnl.Series.Clear(1);\n  end;\nend;\nend.";
    let expected = [
        "function:Run {args}.FPanel.Series.Clear references 7:2",
        "function:Run {recv}.FPanel.Series references 7:2",
        "function:Run {args}.:TPanel.Series.Clear references 8:2",
        "function:Run A calls 12:7",
        "function:Run {args}.Client.New.BaseURL references 14:2",
        "function:Run {recv}.Client.New references 14:2",
        "function:Run {args}.Self.Panel.Clear references 18:4",
        "function:Run {args}.:TPanel.Series.Clear references 19:4",
        "function:Run {recv}.Items references 11:2",
        "function:Run {recv}.Client references 14:2",
    ];
    assert_eq!(reference_rows(&extract(source)), sorted(&expected));
}

// tree-sitter.ts:9693-9695: the routine's class rides along after an `@`, and the reference stands at `at`.
#[test]
fn the_class_and_position_come_from_the_scope_and_at() {
    let source = "program P;\nbegin\n  Run(FPanel.Series.Clear);\nend.";
    let rows = with_pascal(source, |ctx, root| {
        ctx.pascal.scopes.push(super::PascalScope { class_qn: Some("TForm".into()), ..Default::default() });
        ctx.push_pascal_chain_call(find(root, "exprDot", 0), "call", find(root, "exprCall", 0));
        ctx.result.unresolved_references.iter().map(|r| (r.reference_name.clone(), r.line, r.column)).collect::<Vec<_>>()
    });
    assert_eq!(rows, [("{call@TForm}.FPanel.Series.Clear".to_string(), 3, 2)]);
}
