// codechi:test rit
//! VB member-read paths, pinned against the fork's tree-sitter.ts:6946-7069.
use ::shared::{ExtractionResult, NodeKind};
use super::vbnet_support::{extract, node};

const READS: &str = r#"Public Class Demo
    Private _h As Holder
    Sub Run(x As Holder, sender As Object)
        Dim a = x.Normal
        Dim b = Me._h.Title
        With x
            .Value = 1
        End With
        Dim c = New Holder With {.Switch = True}
        Dim d = DirectCast(sender, Holder).Title
        x.Reset()
    End Sub
End Class
"#;

fn read_at(result: &ExtractionResult, name: &str, line: u32) {
    let run = node(result, NodeKind::Method, "Run");
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == run.id && r.reference_kind.as_str() == "references" && r.reference_name == name && r.line == line), "missing read {name} on {line}: {:?}", result.unresolved_references);
}

// Fork extractVbMemberRead: tree-sitter.ts:6946-7069; fork-extract Reads.vb.
#[test]
fn zit_vbnet_read_receiver_path() {
    let r = extract(READS);
    read_at(&r, "x.Normal", 4);
}

#[test]
fn zit_vbnet_read_nested_receiver_paths() {
    let r = extract(READS);
    read_at(&r, "Me._h.Title", 5);
    read_at(&r, "Me._h", 5);
}

#[test]
fn zit_vbnet_read_with_receiver() {
    let r = extract(READS);
    read_at(&r, "x.Value", 7);
}

#[test]
fn zit_vbnet_read_object_initializer_receiver() {
    let r = extract(READS);
    read_at(&r, "{Holder}.Switch", 9);
}

#[test]
fn zit_vbnet_read_cast_receiver() {
    let r = extract(READS);
    read_at(&r, "{Holder}.Title", 10);
}

#[test]
fn zit_vbnet_call_access_is_not_a_member_read() {
    let r = extract(READS);
    let run = node(&r, NodeKind::Method, "Run");
    assert!(r.unresolved_references.iter().any(|x| x.from_node_id == run.id && x.reference_kind.as_str() == "calls" && x.reference_name == "x.Reset" && x.line == 11));
    assert!(!r.unresolved_references.iter().any(|x| x.reference_kind.as_str() == "references" && x.reference_name == "x.Reset"));
}

// vbnet-instance-member-refs.test.ts:318-329
#[test]
fn zit_vbnet_qualified_new_is_not_split_into_reads() {
    let r = extract("Public Class Form1\n    Sub InitializeComponent()\n        Me.ListBox1 = New System.Windows.Forms.ListBox()\n        Dim h = New Sites.Holder\n        Dim n = New Holder().Normal\n        Dim p = DirectCast(sender, System.Windows.Forms.Control).Parent\n    End Sub\nEnd Class\n");
    let reads: Vec<_> = r.unresolved_references.iter().filter(|r| r.reference_kind.as_str() == "references").map(|r| r.reference_name.as_str()).collect();
    assert_eq!(reads, ["Me.ListBox1", "{Holder}.Normal"]);
}
