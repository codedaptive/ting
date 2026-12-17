// codechi:test rit
use super::pascal_test_extractor_tests_support::{extract, node, reference};
use ::shared::{EdgeKind, ExtractionResult, NodeKind};

fn routine(body: &str) -> ExtractionResult {
    extract(&format!("unit Test;\ninterface\nimplementation\nprocedure Outer;\nbegin\n{body}\nend;\nend."))
}

fn calls(result: &ExtractionResult) -> Vec<(&str, u32)> {
    result.unresolved_references.iter().map(|r| (r.reference_name.as_str(), r.line)).collect()
}

// tree-sitter.ts:9783-9785: the walk reaches the calls in every statement it nests.
#[test]
fn calls_in_nested_statements_belong_to_the_routine() {
    let result = routine("  if Ready(1) then\n    Work(2)\n  else\n    while More(3) do\n      Other(4);");
    let outer = node(&result, NodeKind::Function, "Outer", 4, 4);
    for (name, line) in [("Ready", 6), ("Work", 7), ("More", 9), ("Other", 10)] {
        reference(&result, outer, name, EdgeKind::Calls, line);
    }
}

// tree-sitter.ts:9758-9761, 9529-9533: in a `with` body a bare system name may be the object's member.
#[test]
fn a_with_body_drops_bare_system_names_but_keeps_other_calls() {
    let result = routine("  with Obj do\n  begin\n    Delete(1);\n    Work(2);\n  end;\n  Delete(3);");
    let outer = node(&result, NodeKind::Function, "Outer", 4, 4);
    reference(&result, outer, "Work", EdgeKind::Calls, 9);
    reference(&result, outer, "Delete", EdgeKind::Calls, 11);
    assert!(!calls(&result).contains(&("Delete", 8)), "{:?}", calls(&result));
}

// tree-sitter.ts:9762-9771: an anonymous method's calls belong to the routine it is written in.
#[test]
fn an_anonymous_methods_calls_belong_to_the_enclosing_routine() {
    let result = routine("  Run(procedure\n    begin\n      Work(1);\n    end);");
    let outer = node(&result, NodeKind::Function, "Outer", 4, 4);
    reference(&result, outer, "Run", EdgeKind::Calls, 6);
    reference(&result, outer, "Work", EdgeKind::Calls, 8);
}

// The walk leaves the scopes and the `with` depth as it found them (tree-sitter.ts:9759-9761, 9764-9771).
#[test]
fn the_walk_leaves_no_scope_or_with_depth_behind() {
    use super::pascal_probe_tests_support::{find, with_pascal};
    let source = "program P;\nbegin\n  with Obj do Run(procedure begin Work(1); end);\nend.";
    let (scopes, depth) = with_pascal(source, |ctx, root| {
        ctx.visit_pascal_block(find(root, "block", 0), false);
        (ctx.pascal.scopes.len(), ctx.pascal.with_depth)
    });
    assert_eq!((scopes, depth), (0, 0));
}
