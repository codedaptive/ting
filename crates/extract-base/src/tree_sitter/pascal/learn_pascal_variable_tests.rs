// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal};
use super::pascal_reference_rows_tests_support::{reference_rows, sorted};
use super::pascal_test_extractor_tests_support::extract;
use super::PascalScope;
use std::collections::{HashMap, HashSet};

const SOURCE: &str = "program P;\nbegin\n  Run := 0;\n  inC(Count);\n  Work(Other);\nend.";

fn learned(scope: PascalScope, with_depth: usize) -> HashMap<String, HashSet<String>> {
    with_pascal(SOURCE, |ctx, root| {
        ctx.pascal.scopes.push(scope);
        ctx.pascal.with_depth = with_depth;
        ctx.learn_pascal_variable(find(root, "assignment", 0));
        for call in 0..2 {
            ctx.learn_pascal_variable(find(root, "exprCall", call));
        }
        std::mem::take(&mut ctx.pascal.assigned)
    })
}

// tree-sitter.ts:9881-9901: an assignment's target and `Inc`/`Dec`'s first argument (any case) join the names of
// the routine's class; another call's argument does not.
#[test]
fn assigned_and_incremented_names_are_learned_under_the_class() {
    let scope = PascalScope { class_qn: Some("TFoo".into()), ..PascalScope::default() };
    let expected = HashMap::from([("TFoo".to_string(), HashSet::from(["run".to_string(), "count".to_string()]))]);
    assert_eq!(learned(scope, 0), expected);
}

// tree-sitter.ts:9882, 9894: nothing in a `with` body; not the routine's own name nor a name it declares.
#[test]
fn with_bodies_the_routines_name_and_its_locals_are_not_learned() {
    assert!(learned(PascalScope::default(), 1).is_empty());
    let scope = PascalScope {
        locals: HashMap::from([("count".to_string(), None)]),
        routine: Some("run".into()),
        ..PascalScope::default()
    };
    assert!(learned(scope, 0).is_empty());
}

// The fork dist's extractFromSource: `Run` and `Count`, assigned, are no reads; `Other` is.
#[test]
fn a_learned_name_is_not_read() {
    let source = "program P;\nbegin\n  Run := 0;\n  Inc(Count);\n  if Run > Count then Work(Other);\nend.";
    let expected =
        ["file:Test.pas Inc calls 4:2", "file:Test.pas Work calls 5:22", "file:Test.pas {read}.Other references 5:27"];
    assert_eq!(reference_rows(&extract(source)), sorted(&expected));
}
