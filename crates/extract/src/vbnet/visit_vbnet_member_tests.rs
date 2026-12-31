// codechi:test rit
use super::test_support::extract;
use ::shared::{ExtractionResult, NodeKind};

/// (kind, name) of every node except the file's.
fn declared(result: &ExtractionResult) -> Vec<(NodeKind, &str)> {
    result.nodes.iter().filter(|n| n.kind != NodeKind::File).map(|n| (n.kind, n.name.as_str())).collect()
}

/// The calls owned by the node named `owner`, as (target, line).
fn calls_of<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<(&'a str, u32)> {
    let id = &result.nodes.iter().find(|n| n.name == owner).unwrap().id;
    result
        .unresolved_references
        .iter()
        .filter(|r| &r.from_node_id == id && r.reference_kind.as_str() == "calls")
        .map(|r| (r.reference_name.as_str(), r.line))
        .collect()
}

#[test]
fn zut_a_constructor_is_the_method_new_owning_its_body() {
    let result = extract("Class A\n    Public Sub New(ByVal id As Integer)\n        Setup(id)\n    End Sub\nEnd Class\n");
    assert_eq!(declared(&result), [(NodeKind::Class, "A"), (NodeKind::Method, "New")]);
    assert_eq!(calls_of(&result, "New"), [("Setup", 3)]);
    assert_eq!(calls_of(&result, "A"), []);
}

#[test]
fn zut_events_are_fields() {
    let result = extract("Class A\n    Public Event Paid(ByVal amount As Decimal)\nEnd Class\n");
    assert_eq!(declared(&result), [(NodeKind::Class, "A"), (NodeKind::Field, "Paid")]);
}

#[test]
fn zut_a_custom_event_owns_its_accessor_code() {
    let source = "Class A\n    Public Custom Event Changed As EventHandler\n        AddHandler(ByVal value As EventHandler)\n            Attach(value)\n        End AddHandler\n        RemoveHandler(ByVal value As EventHandler)\n        End RemoveHandler\n        RaiseEvent(ByVal sender As Object, ByVal e As EventArgs)\n            Notify(e)\n        End RaiseEvent\n    End Event\nEnd Class\n";
    let result = extract(source);
    assert_eq!(declared(&result), [(NodeKind::Class, "A"), (NodeKind::Field, "Changed")]);
    assert_eq!(calls_of(&result, "Changed"), [("Attach", 4), ("Notify", 9)]);
}
