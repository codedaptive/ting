// codechi:test rit
use super::test_support::with_tree;
use super::vbnet_member_read;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

/// Every read the method body `body` makes, as (name, line, column), walking each node with its tree parent.
fn reads(body: &str) -> Vec<(String, usize, usize)> {
    fn walk(node: Node, source: &str, out: &mut Vec<(String, usize, usize)>) {
        if let Some((name, at)) = vbnet_member_read(node, node.parent(), &WalkSource::utf8(source)) {
            out.push((name, at.start_position().row + 1, at.start_position().column));
        }
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            walk(child, source, out);
        }
    }
    let source = format!("Class C\n    Sub M()\n{body}    End Sub\nEnd Class\n");
    let mut out = Vec::new();
    with_tree(&source, |root| walk(root, &source, &mut out));
    out
}

#[test]
fn zut_a_read_carries_its_receiver_path() {
    assert_eq!(reads("        Dim a = x.Normal\n"), [("x.Normal".to_string(), 3, 16)]);
    assert_eq!(
        reads("        Dim b = Me._h.Title\n"),
        [("Me._h.Title".to_string(), 3, 16), ("Me._h".to_string(), 3, 16)]
    );
    assert_eq!(reads("        AppSession.CurrentUser = \"demo\"\n"), [("AppSession.CurrentUser".to_string(), 3, 8)]);
}

#[test]
fn zut_with_and_initializer_members_read_through_their_target() {
    assert_eq!(reads("        With x\n            .Value = 1\n        End With\n"), [("x.Value".to_string(), 4, 12)]);
    assert_eq!(
        reads("        Dim c = New Holder With {.Switch = True}\n"),
        [("{Holder}.Switch".to_string(), 3, 33)]
    );
    assert_eq!(reads("        Dim d = DirectCast(sender, Holder).Title\n"), [("{Holder}.Title".to_string(), 3, 16)]);
}

#[test]
fn zut_a_callee_is_not_a_read() {
    assert_eq!(reads("        x.Reset()\n        x.Add(1)\n"), Vec::<(String, usize, usize)>::new());
}

#[test]
fn zut_dotnet_split_new_and_anonymous_members_are_not_reads() {
    assert_eq!(reads("        Dim s = String.Empty\n        Dim p = System.IO.Path.Sep\n"), Vec::<(String, usize, usize)>::new());
    assert_eq!(reads("        Dim h = New Sites.Holder\n"), Vec::<(String, usize, usize)>::new());
    assert_eq!(reads("        Dim a = New With {.X = 1}\n"), Vec::<(String, usize, usize)>::new());
}

#[test]
fn zut_a_root_read_takes_its_tree_parent() {
    let source = "Class C\n    Sub M()\n        x.Reset()\n    End Sub\nEnd Class\n";
    with_tree(source, |root| {
        let access = super::test_support::first_of_kind(root, "member_access_expression");
        assert!(vbnet_member_read(access, None, &WalkSource::utf8(source)).is_none());
    });
}
