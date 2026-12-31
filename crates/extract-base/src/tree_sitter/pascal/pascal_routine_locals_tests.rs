// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal};
use std::collections::HashMap;

const ROUTINE: &str = "program P;\nfunction TFoo.Run(A: TBar; var B, C: Integer): TResult;\nvar\n  L: TList;\nconst\n  K = 1;\nbegin\nend;\nbegin\nend.";

fn names(entries: &[(&str, Option<&str>)]) -> HashMap<String, Option<String>> {
    entries.iter().map(|(n, t)| (n.to_string(), t.map(str::to_string))).collect()
}

// tree-sitter.ts:9377-9392: `result` with the return type, then the parameters.
#[test]
fn the_header_declares_result_and_the_parameters() {
    let locals = with_pascal(ROUTINE, |ctx, root| ctx.pascal_routine_locals(find(root, "defProc", 0), true));
    let header = [("result", Some("TResult")), ("a", Some("TBar")), ("b", Some("Integer")), ("c", Some("Integer"))];
    assert_eq!(locals, names(&header));
}

// Without `header_only` the `var` and `const` sections join; a constant with no written type has none.
#[test]
fn the_sections_join_the_header_without_header_only() {
    let locals = with_pascal(ROUTINE, |ctx, root| ctx.pascal_routine_locals(find(root, "defProc", 0), false));
    let all = [
        ("result", Some("TResult")),
        ("a", Some("TBar")),
        ("b", Some("Integer")),
        ("c", Some("Integer")),
        ("l", Some("TList")),
        ("k", None),
    ];
    assert_eq!(locals, names(&all));
}

#[test]
fn a_procedures_result_has_no_type() {
    let source = "program P;\nprocedure Run;\nbegin\nend;\nbegin\nend.";
    let locals = with_pascal(source, |ctx, root| ctx.pascal_routine_locals(find(root, "defProc", 0), true));
    assert_eq!(locals, names(&[("result", None)]));
}

// An anonymous method is its own header.
#[test]
fn an_anonymous_method_declares_its_parameters_and_result() {
    let source = "program P;\nbegin\n  Run(function(S: TStr): TRes begin end);\nend.";
    let locals = with_pascal(source, |ctx, root| ctx.pascal_routine_locals(find(root, "lambda", 0), false));
    assert_eq!(locals, names(&[("result", Some("TRes")), ("s", Some("TStr"))]));
}
