// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal};
use super::{PascalAssignedTo, PascalScope};
use std::collections::HashMap;

// The fork's pascalAssignmentTarget (tree-sitter.ts:10109-10124) called by node on each assignment's target, with
// `G: TGet`, `P` of a routine type and `R` of no named type declared: a name or dotted name as written, a local's head
// as its type, the mode for a bare routine-typed (`ref`) or unnamed-typed (`read`) local, `None` for a dotted name
// from the latter or a target that is no name.
#[test]
fn targets_as_the_fork_reads_them() {
    let source = "program P;\nbegin\n  Callback := A;\n  FEvents.OnGet := A;\n  G := A;\n  P := A;\n  R := A;\n  \
                  R.X := A;\n  G.OnGet := A;\n  Items[0] := A;\nend.";
    let found = with_pascal(source, |ctx, root| {
        let locals = HashMap::from([
            ("g".to_string(), Some("TGet".to_string())),
            ("p".to_string(), Some("procedure".to_string())),
            ("r".to_string(), None),
        ]);
        ctx.pascal.scopes.push(PascalScope { locals, ..PascalScope::default() });
        (0..8).map(|i| ctx.pascal_assignment_target(find(root, "assignment", i).named_child(0), None)).collect::<Vec<_>>()
    });
    let target = |name: &str| Some(PascalAssignedTo::Target(name.to_string()));
    let expected = [
        target("Callback"),
        target("FEvents.OnGet"),
        target(":TGet"),
        Some(PascalAssignedTo::Mode("ref")),
        Some(PascalAssignedTo::Mode("read")),
        None,
        target(":TGet.OnGet"),
        None,
    ];
    assert_eq!(found, expected);
}
