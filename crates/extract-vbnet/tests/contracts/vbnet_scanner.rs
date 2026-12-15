//! Scanner-backed VB.NET fixtures from extraction.test.ts:12419-12487.
use ::shared_model::NodeKind;
use super::vbnet_support::{extract, node, reference};

// extraction.test.ts:12420-12437
#[test]
fn zit_vbnet_xml_literal_keeps_following_methods() {
    let r = extract(r#"Class Muxer
    Function WriteTags() As Object
        Dim xml = <Tags>
                      <%= From tag In Tags Select <Tag><Name><%= tag.Name %></Name></Tag> %>
                  </Tags>
        Return xml
    End Function

    Sub After()
        Log("still extracted")
    End Sub
End Class
"#);
    for name in ["WriteTags", "After"] { node(&r, NodeKind::Method, name); }
}

// extraction.test.ts:12439-12453
#[test]
fn zit_vbnet_multiline_linq() {
    let r = extract("Class T\n    Function Big() As Integer\n        Dim big = From l In _lines\n                  Where l.Length > 3\n                  Select l.Length\n        Return big.Sum()\n    End Function\nEnd Class\n");
    node(&r, NodeKind::Method, "Big");
    reference(&r, "calls", "big.Sum");
}

// extraction.test.ts:12455-12473
#[test]
fn zit_vbnet_mustoverride_members() {
    let r = extract("MustInherit Class VideoEncoder\n    MustOverride ReadOnly Property OutputExt As String\n\n    Public MustOverride Sub ShowConfigDialog(Optional param As Object = Nothing)\n\n    MustOverride Function GetError() As String\n\n    Sub New()\n        CanEdit = True\n    End Sub\nEnd Class\n");
    for name in ["ShowConfigDialog", "GetError", "New"] { node(&r, NodeKind::Method, name); }
    node(&r, NodeKind::Property, "OutputExt");
}

// extraction.test.ts:12475-12486
#[test]
fn zit_vbnet_nullable_declarator() {
    let r = extract("Class T\n    Sub M(folderInfo As Object)\n        Dim SteamFolderData? = Parser.GetSteamNameAndID(folderInfo)\n        Use(SteamFolderData)\n    End Sub\nEnd Class\n");
    reference(&r, "calls", "Parser.GetSteamNameAndID");
}

#[test]
fn pre_parse_adds_only_a_missing_final_newline() {
    use extract_base::tree_sitter::LanguageHooks;
    use extract_vbnet::VbnetExtractor;
    for source in ["Class A\nEnd Class", "Class A\nEnd Class\n"] {
        assert_eq!(VbnetExtractor.pre_parse(source, "a.vb"), "Class A\nEnd Class\n");
    }
}
