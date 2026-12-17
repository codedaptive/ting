// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal};
use super::pascal_reference_rows_tests_support::{reference_rows, sorted};
use super::pascal_test_extractor_tests_support::extract;
use super::PascalScope;

// The fork dist's extractFromSource (tree-sitter.ts:9561-9588): a receiver's paren-less links are `recv` names, its
// paren'd calls and an index's calls are calls, and a generic type's receiver names nothing.
#[test]
fn receivers_are_read_as_the_fork_reads_them() {
    let source = "program P;\nbegin\n  X := GetList.Count.Value;\n  X := TList<Integer>.Create.Count;\n  \
                  X := List[Pick(1)].Count;\n  X := A(1).B;\n  Y := Client.New.BaseURL(1).Go;\nend.";
    let expected = [
        "file:Test.pas {recv}.GetList.Count references 3:7",
        "file:Test.pas {read=X}.GetList.Count.Value references 3:7",
        "file:Test.pas Pick calls 5:12",
        "file:Test.pas A calls 6:7",
        "file:Test.pas {args}.Client.New.BaseURL references 7:7",
        "file:Test.pas {recv}.Client.New references 7:7",
        "file:Test.pas {recv}.GetList references 3:7",
        "file:Test.pas {recv}.List references 5:7",
        "file:Test.pas {recv}.Client references 7:7",
    ];
    assert_eq!(reference_rows(&extract(source)), sorted(&expected));
}

// tree-sitter.ts:9564-9571: without `names` a receiver's paren-less links are not read; with it the dotted link is a
// reference and the bare head waits as a read.
#[test]
fn names_decides_whether_paren_less_links_are_read() {
    let source = "program P;\nbegin\n  X := GetList.Count.Value;\nend.";
    let run = |names: bool| {
        with_pascal(source, |ctx, root| {
            ctx.pascal.scopes.push(PascalScope::default());
            ctx.extract_pascal_receiver_calls(find(root, "exprDot", 0).named_child(0), names);
            let refs: Vec<String> = ctx.result.unresolved_references.iter().map(|r| r.reference_name.clone()).collect();
            let reads: Vec<String> = ctx.pascal.reads.iter().map(|r| r.reference.reference_name.clone()).collect();
            (refs, reads)
        })
    };
    assert_eq!(run(false), (vec![], vec![]));
    assert_eq!(run(true), (vec!["{recv}.GetList.Count".to_string()], vec!["{recv}.GetList".to_string()]));
}
