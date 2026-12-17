// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal};
use super::pascal_reference_rows_tests_support::{reference_rows, sorted};
use super::pascal_test_extractor_tests_support::extract;
use super::PascalScope;

// The fork dist's extractFromSource (tree-sitter.ts:9801-9873): a statement's name is a `call`, a value a `read`, an
// event's value a `ref` carrying its target, a receiver a `recv`, each with the routine's class; a local's member is
// written from its type; the class's field and a lowercase word read for its value are left out.
#[test]
fn bare_names_are_recorded_as_the_fork_records_them() {
    let source = "unit Test;\ninterface\ntype\n  TFoo = class\n    FCount: Integer;\n    procedure Run;\n  end;\n\
                  implementation\nprocedure TFoo.Run;\nvar Local: TFoo;\nbegin\n  Before;\n  if Ready then Work(Local.Value);\n  \
                  FCount := Compute + Local.Value;\n  OnClick := ButtonClick;\n  X := GetList.Count;\n  y := counter;\nend;\nend.";
    let expected = [
        "method:TFoo::Run {call@TFoo}.Before references 12:2",
        "method:TFoo::Run Work calls 13:16",
        "method:TFoo::Run {read@TFoo}.:TFoo.Value references 13:21",
        "method:TFoo::Run {read@TFoo}.:TFoo.Value references 14:22",
        "method:TFoo::Run {read=X@TFoo}.GetList.Count references 16:7",
        "method:TFoo::Run {read@TFoo}.Ready references 13:5",
        "method:TFoo::Run {read@TFoo}.Compute references 14:12",
        "method:TFoo::Run {ref=OnClick@TFoo}.ButtonClick references 15:13",
        "method:TFoo::Run {recv@TFoo}.GetList references 16:7",
    ];
    assert_eq!(reference_rows(&extract(source)), sorted(&expected));
}

// The fork dist's extractFromSource (tree-sitter.ts:9821): in a `with` body only an event's bare method is linked.
#[test]
fn a_with_body_links_only_an_events_method() {
    let source = "program P;\nvar Obj: TObj;\nbegin\n  with Obj do\n  begin\n    Ready;\n    OnClick := Handler;\n    \
                  Self.Panel.Clear;\n    Panel.Items.Clear;\n    Total := Count;\n  end;\nend.";
    let expected = ["file:Test.pas {call}.Self.Panel.Clear references 8:4", "file:Test.pas {ref}.Handler references 7:15"];
    assert_eq!(reference_rows(&extract(source)), sorted(&expected));
}

// tree-sitter.ts:9870-9872: a bare name not run as a statement waits as a read under its class; a statement's goes
// straight to the references.
#[test]
fn a_bare_read_waits_for_the_flush() {
    let source = "program P;\nbegin\n  Before;\n  X := Ready;\nend.";
    let (references, reads) = with_pascal(source, |ctx, root| {
        ctx.pascal.scopes.push(PascalScope { class_qn: Some("TFoo".into()), ..PascalScope::default() });
        ctx.extract_pascal_parenless_name(find(root, "identifier", 1), Some(find(root, "statement", 0)));
        ctx.extract_pascal_parenless_name(find(root, "identifier", 3), Some(find(root, "assignment", 0)));
        let references: Vec<String> = ctx.result.unresolved_references.iter().map(|r| r.reference_name.clone()).collect();
        let reads: Vec<(String, String, String)> = ctx
            .pascal
            .reads
            .iter()
            .map(|r| (r.reference.reference_name.clone(), r.scope.clone(), r.name.clone()))
            .collect();
        (references, reads)
    });
    assert_eq!(references, ["{call@TFoo}.Before"]);
    assert_eq!(reads, [("{read=X@TFoo}.Ready".to_string(), "TFoo".to_string(), "ready".to_string())]);
}
