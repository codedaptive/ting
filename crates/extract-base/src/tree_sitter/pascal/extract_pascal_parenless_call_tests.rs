// codechi:test zit
use super::pascal_reference_rows_tests_support::{reference_rows, sorted};
use super::pascal_test_extractor_tests_support::extract;

// The fork dist's extractFromSource on this program (tree-sitter.ts:9606-9662): a simple call is its dotted name
// with its receiver's calls and links; a `TFoo` factory chain is `TFoo.GetInstance().DoIt` plus the inner call; any
// other chain is typed link by link.
#[test]
fn statement_level_dots_are_calls_as_the_fork_records_them() {
    let source = "program P;\nbegin\n  Obj.Free;\n  TFoo.GetInstance.DoIt;\n  TFoo.GetInstance().DoIt;\n  \
                  FPanel.Series.BeginUpdate;\n  List[GetIndex(1)].Clear;\n  GetPanel(1).Series.Clear;\nend.";
    let expected = [
        "file:Test.pas Obj.Free calls 3:2",
        "file:Test.pas TFoo.GetInstance calls 4:2",
        "file:Test.pas TFoo.GetInstance().DoIt calls 4:2",
        "file:Test.pas TFoo.GetInstance calls 5:2",
        "file:Test.pas TFoo.GetInstance().DoIt calls 5:2",
        "file:Test.pas {call}.FPanel.Series.BeginUpdate references 6:2",
        "file:Test.pas {recv}.FPanel.Series references 6:2",
        "file:Test.pas GetIndex calls 7:7",
        "file:Test.pas Clear calls 7:2",
        "file:Test.pas {call}.GetPanel.Series.Clear references 8:2",
        "file:Test.pas GetPanel calls 8:2",
        "file:Test.pas {recv}.Obj references 3:2",
        "file:Test.pas {recv}.List references 7:2",
    ];
    assert_eq!(reference_rows(&extract(source)), sorted(&expected));
}

