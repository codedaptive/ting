// codechi:test rit
//! Member traversal from vbnet-member-bodies.test.ts:51-97,153-198, pinned with fork-extract.
use ::shared::{EdgeKind, ExtractionResult, NodeKind};
use super::vbnet_support::{extract, node};

const SOURCE: &str = r#"Public Structure UserMedia
    Public State As States
    Private Count As Integer
    Public Enum States
        Unknown
        Downloaded
    End Enum
    Public ReadOnly Property Name As String
        Get
            Return Helper.Format(State)
        End Get
    End Property
    Public Sub New(ByVal s As States)
        State = s
        Helper.Log("created")
    End Sub
    Public Function IsDone() As Boolean
        Return State = States.Downloaded
    End Function
End Structure
Public Class Box
    Private _items As New Widget(1)
    Private _helper As Helper = New Helper(1)
    Private Shared ReadOnly Def As Integer = Helper.Compute(3), Other As Integer = Helper.Seed()
    Public Property Value As Integer
        Get
            Return Helper.Compute(1)
        End Get
        Set(ByVal v As Integer)
            Helper.Store(v)
        End Set
    End Property
    Public Property Auto As Integer = Helper.Seed()
    Public ReadOnly Property Lst As New Widget
    Public Custom Event Changed As EventHandler
        AddHandler(ByVal value As EventHandler)
            Helper.Attach(value)
        End AddHandler
        RemoveHandler(ByVal value As EventHandler)
        End RemoveHandler
        RaiseEvent(ByVal sender As Object, ByVal e As EventArgs)
            Helper.Log("raised")
        End RaiseEvent
    End Event
End Class
"#;

fn member_ref(r: &ExtractionResult, kind: NodeKind, member: &str, ref_kind: &str, target: &str, line: u32) {
    let owner = node(r, kind, member);
    assert!(r.unresolved_references.iter().any(|x| x.from_node_id == owner.id && x.reference_kind.as_str() == ref_kind && x.reference_name == target && x.line == line), "missing {ref_kind} {target} from {member}: {:?}", r.unresolved_references);
}

// vbnet-member-bodies.test.ts:153-170
#[test]
fn zit_vbnet_structure_contains_every_member() {
    let r = extract(SOURCE);
    let owner = node(&r, NodeKind::Struct, "UserMedia");
    for (kind, name) in [(NodeKind::Field, "State"), (NodeKind::Field, "Count"), (NodeKind::Enum, "States"), (NodeKind::Property, "Name"), (NodeKind::Method, "New"), (NodeKind::Method, "IsDone")] {
        let child = node(&r, kind, name);
        assert!(r.edges.iter().any(|e| e.kind == EdgeKind::Contains && e.source == owner.id && e.target == child.id), "missing containment of {name}");
    }
    assert_eq!(node(&r, NodeKind::EnumMember, "Downloaded").qualified_name, "UserMedia::States::Downloaded");
}

// vbnet-member-bodies.test.ts:170-171
#[test]
fn zit_vbnet_constructor_body_reference_belongs_to_constructor() {
    let r = extract(SOURCE);
    member_ref(&r, NodeKind::Method, "New", "calls", "Helper.Log", 15);
}

// vbnet-member-bodies.test.ts:174-176
#[test]
fn zit_vbnet_property_accessors_own_calls() {
    let r = extract(SOURCE);
    member_ref(&r, NodeKind::Property, "Value", "calls", "Helper.Compute", 27);
    member_ref(&r, NodeKind::Property, "Value", "calls", "Helper.Store", 30);
    member_ref(&r, NodeKind::Property, "Name", "calls", "Helper.Format", 10);
}

// vbnet-member-bodies.test.ts:179-181
#[test]
fn zit_vbnet_property_initializers_own_references() {
    let r = extract(SOURCE);
    member_ref(&r, NodeKind::Property, "Auto", "calls", "Helper.Seed", 33);
    member_ref(&r, NodeKind::Property, "Lst", "instantiates", "Widget", 34);
}

// vbnet-member-bodies.test.ts:184-188
#[test]
fn zit_vbnet_field_initializers_are_attributed_per_declarator() {
    let r = extract(SOURCE);
    member_ref(&r, NodeKind::Field, "Def", "calls", "Helper.Compute", 24);
    member_ref(&r, NodeKind::Field, "Other", "calls", "Helper.Seed", 24);
    member_ref(&r, NodeKind::Field, "_items", "instantiates", "Widget", 22);
    member_ref(&r, NodeKind::Field, "_helper", "instantiates", "Helper", 23);
}

// vbnet-member-bodies.test.ts:191-193; RaiseEvent body additionally pinned by fork-extract.
#[test]
fn zit_vbnet_custom_event_accessors_own_calls() {
    let r = extract(SOURCE);
    member_ref(&r, NodeKind::Field, "Changed", "calls", "Helper.Attach", 37);
    member_ref(&r, NodeKind::Field, "Changed", "calls", "Helper.Log", 42);
}

// vbnet-member-bodies.test.ts:195-198
#[test]
fn zit_vbnet_member_body_references_do_not_belong_to_class() {
    let r = extract(SOURCE);
    let owner = node(&r, NodeKind::Class, "Box");
    member_ref(&r, NodeKind::Property, "Auto", "calls", "Helper.Seed", 33);
    assert!(!r.unresolved_references.iter().any(|x| x.from_node_id == owner.id && ["calls", "instantiates"].contains(&x.reference_kind.as_str())));
}
