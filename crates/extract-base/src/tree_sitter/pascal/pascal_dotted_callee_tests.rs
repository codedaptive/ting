// codechi:test rit
use super::pascal_test_extractor_tests_support::{extract, node, reference};
use ::shared::{EdgeKind, ExtractionResult, NodeKind, ReferenceKind};

fn routine(body: &str) -> ExtractionResult {
    extract(&format!("unit Test;\ninterface\nimplementation\nprocedure Outer;\nbegin\n{body}\nend;\nend."))
}

fn call_names(result: &ExtractionResult) -> Vec<&str> {
    let calls = ReferenceKind::Edge(EdgeKind::Calls);
    result.unresolved_references.iter().filter(|r| r.reference_kind == calls).map(|r| r.reference_name.as_str()).collect()
}

// tree-sitter.ts:9512-9518: a receiver of identifiers alone names the call `Obj.Method`.
#[test]
fn a_call_on_identifiers_is_named_by_the_dotted_path() {
    let result = routine("  Obj.Method(1);");
    let outer = node(&result, NodeKind::Function, "Outer", 4, 4);
    reference(&result, outer, "Obj.Method", EdgeKind::Calls, 6);
}

// tree-sitter.ts:9483-9505: a `TFoo`/`IFoo` factory's result names the call through the factory.
#[test]
fn a_call_on_a_class_factorys_result_is_named_through_the_factory() {
    let result = routine("  TFoo.GetInstance().DoIt(1);\n  IBar().Run(2);");
    let outer = node(&result, NodeKind::Function, "Outer", 4, 4);
    reference(&result, outer, "TFoo.GetInstance().DoIt", EdgeKind::Calls, 6);
    reference(&result, outer, "IBar().Run", EdgeKind::Calls, 7);
}

// tree-sitter.ts:9502-9510: any other chain is never left to its outer method's bare name.
#[test]
fn another_chain_is_not_called_by_its_last_name() {
    let result = routine("  FPanel.Series().Clear(1);\n  TLog.Create.Write(2);\n  Tfoo.Make().Run(3);\n  Unit1.TFoo.Make(4);");
    let names = call_names(&result);
    let chains = ["FPanel.Series().Clear", "TLog.Create.Write", "Tfoo.Make().Run", "Unit1.TFoo.Make"];
    for name in ["Clear", "Write", "Run", "Make"].into_iter().chain(chains) {
        assert!(!names.contains(&name), "{name} in {names:?}");
    }
}
