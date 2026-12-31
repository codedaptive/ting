// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal};

fn calls(source: &str, receiver_link: bool) -> Vec<(String, u32, u32)> {
    with_pascal(source, |ctx, root| {
        ctx.extract_pascal_receiver_call(find(root, "exprCall", 0), receiver_link);
        ctx.result.unresolved_references.iter().map(|r| (r.reference_name.clone(), r.line, r.column)).collect()
    })
}

// tree-sitter.ts:9590-9594, 9466-9530: the receiver's call is read as any call is.
#[test]
fn a_receivers_call_is_a_call() {
    assert_eq!(calls("program P;\nbegin\n  X := A(1).B;\nend.", false), [("A".to_string(), 3, 7)]);
}

// tree-sitter.ts:9520-9521: as a receiver's link, `Obj.Method` keeps its name but a bare method name (`Go` through a
// parenthesized receiver) is not recorded; outside a chain it is.
#[test]
fn as_a_link_only_a_precise_name_is_recorded() {
    assert_eq!(calls("program P;\nbegin\n  X := Obj.Go(1).B;\nend.", true), [("Obj.Go".to_string(), 3, 7)]);
    let parenthesized = "program P;\nbegin\n  X := (Y).Go(1).B;\nend.";
    assert_eq!(calls(parenthesized, true), []);
    assert_eq!(calls(parenthesized, false), [("Go".to_string(), 3, 7)]);
}
