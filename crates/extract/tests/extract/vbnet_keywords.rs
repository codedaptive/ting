// codechi:test rit
//! Keyword-prefixed identifiers from vbnet-keyword-prefixed-names.test.ts.
use ::shared::{NodeKind, Visibility};
use super::vbnet_support::{extract, node};

// vbnet-keyword-prefixed-names.test.ts:26-41,58-63
#[test]
fn zit_vbnet_keyword_prefixed_field_and_method_names() {
    let r = extract("Public Class Holder\n    Public Shared Shared1 As Integer\n    Public Shared SharedCache As Integer\n    Public Dimension As Integer\n    Public Endpoint As String\n    Public PublicKey As String\n    Private Property1 As Integer\n    Public Shared Function SharedHelper() As Integer\n        Return 1\n    End Function\n    Public Sub EndSession()\n    End Sub\n    Public Normal As Integer\nEnd Class\n");
    let fields: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Field).map(|n| n.name.as_str()).collect();
    assert_eq!(fields, ["Shared1", "SharedCache", "Dimension", "Endpoint", "PublicKey", "Property1", "Normal"]);
    let methods: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Method).map(|n| n.name.as_str()).collect();
    assert_eq!(methods, ["SharedHelper", "EndSession"]);
}

// vbnet-keyword-prefixed-names.test.ts:65-79
#[test]
fn zit_vbnet_modifiers_do_not_split_identifiers() {
    let modifiers = ["Public", "Private", "Protected", "Friend", "ReadOnly", "WriteOnly", "Shared", "Shadows", "MustInherit", "NotInheritable", "Overrides", "NotOverridable", "Overridable", "Overloads", "WithEvents", "Widening", "Narrowing", "Partial", "Async", "Iterator", "Dim", "Const", "Static", "MustOverride"];
    let mut source = String::from("Public Class Fields\n");
    let mut expected = Vec::new();
    for m in modifiers {
        let names = [format!("{m}Field"), format!("{}UPPER", m.to_uppercase()), format!("{}lower", m.to_lowercase())];
        source.push_str(&format!("    Private {} As Integer\n    PUBLIC SHARED {} As Integer\n    friend {} As Integer\n", names[0], names[1], names[2]));
        expected.extend(names);
    }
    source.push_str("End Class\n");
    let r = extract(&source);
    let fields: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Field).map(|n| n.name.as_str()).collect();
    assert_eq!(fields, expected);
}

// vbnet-keyword-prefixed-names.test.ts:81-100
#[test]
fn zit_vbnet_field_modifiers_and_visibility() {
    let r = extract("Public Class Settings\n    Public Shared ReadOnly Limit As Integer = 1\n    Public Shared SharedCache As Integer\n    Protected Friend Inherited As Integer\n    Private Protected Derived As Integer\n    Friend FriendlyName As String\n    Private Const ConstantRate As Integer = 2\nEnd Class\n");
    let names: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Field || n.kind == NodeKind::Constant).map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["Limit", "SharedCache", "Inherited", "Derived", "FriendlyName", "ConstantRate"]);
    assert_eq!(node(&r, NodeKind::Field, "SharedCache").is_static, Some(true));
    assert_eq!(node(&r, NodeKind::Field, "Inherited").visibility, Some(Visibility::Protected));
    assert_eq!(node(&r, NodeKind::Field, "Derived").visibility, Some(Visibility::Private));
    assert_eq!(node(&r, NodeKind::Field, "FriendlyName").visibility, Some(Visibility::Internal));
}

// vbnet-keyword-prefixed-names.test.ts:102-115
#[test]
fn zit_vbnet_new_constructor_and_prefixed_methods() {
    let r = extract("Public Class Menu\n    Public Sub New()\n    End Sub\n    Shared Sub New()\n    End Sub\n    Private Sub NewFromDefaultsToolStripMenuItem_Click() Handles NewFromDefaultsToolStripMenuItem.Click\n    End Sub\n    Public Sub NewItem()\n    End Sub\nEnd Class\n");
    let methods: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Method).map(|n| n.name.as_str()).collect();
    assert_eq!(methods, ["New", "New", "NewFromDefaultsToolStripMenuItem_Click", "NewItem"]);
}

// vbnet-keyword-prefixed-names.test.ts:117-143
#[test]
fn zit_vbnet_keyword_prefixed_statements() {
    let r = extract("Public Class Encoder\n    Private ConstVBV As New BoolParam()\n    Sub Apply()\n        ConstVBV.Value = False\n        ConstVBV.Reset()\n        ConstructPath()\n        DimSomething()\n        Constants.Reload()\n        Dim constructor As Object = Nothing\n        constructor = Nothing\n    End Sub\nEnd Class\n");
    let fields: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Field).map(|n| n.name.as_str()).collect();
    assert_eq!(fields, ["ConstVBV"]);
    let refs: Vec<_> = r.unresolved_references.iter().filter(|r| ["calls", "references"].contains(&r.reference_kind.as_str())).map(|r| format!("{} {}", r.reference_kind, r.reference_name)).collect();
    assert_eq!(refs, ["references ConstVBV.Value", "calls ConstVBV.Reset", "calls ConstructPath", "calls DimSomething", "calls Constants.Reload"]);
}

// vbnet-keyword-prefixed-names.test.ts:146-161
#[test]
fn zit_vbnet_attributes_start_the_class() {
    let r = extract("Imports System\n\n<Serializable>\n<ComVisible(False)>\nPublic Class Settings\nEnd Class\n\n<Serializable>\nClass Plain\nEnd Class\n");
    let classes: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Class).map(|n| (n.name.as_str(), n.start_line)).collect();
    assert_eq!(classes, [("Settings", 3), ("Plain", 8)]);
}
