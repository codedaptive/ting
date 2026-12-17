// codechi:test rit
//! Extraction preconditions for the fork's VB.NET resolution cases; values from fork-extract.
use ::shared::{ExtractionResult, NodeKind};
use super::vbnet_support::{extract, node};

const SOURCE: &str = r#"Namespace API.Instagram
    Friend Class UserData : Inherits API.Base.UserDataBase
        Friend Sub SetTagsLimit()
            Dim aStr$ = $"Enter the number of posts from user {ToString()}"
            Me.Refresh()
            Log(aStr)
        End Sub
        Private Class Counter
            Friend Sub Tick()
                Report()
            End Sub
        End Class
        Private Shared Sub Report()
        End Sub
    End Class
End Namespace
Public Class Consumer
    Public Sub Run()
        Dim id As Guid = AppSession.SessionId
        AppSession.CurrentUser = "demo"
        Console.WriteLine(AppSession.GetGreeting())
    End Sub
End Class
Public Class ThemeManager
    Public Sub Apply(ByVal palette As Object)
        Dim _backColor As ColorHSL = New ColorHSL(0, 0.01, 0.1, 1)
        Dim _controlBackColor As ColorHSL = _backColor.AddLuminance(0.025)
        For Each backgroundColor In palette
            backgroundColor.AddLuminance(-0.1)
        Next
        Dim server = FrameServerFactory.Create("video.mkv")
    End Sub
End Class
Public Class AudioProfile
    Public Function IsInputSupported(ByVal inputs As Object, ByVal ext As String) As Boolean
        For Each supported In inputs
            If supported.Contains(ext) Then Return True
        Next
        Return False
    End Function
End Class
"#;

fn refs<'a>(r: &'a ExtractionResult, owner_kind: NodeKind, owner_name: &str) -> Vec<(&'static str, &'a str, u32)> {
    let owner = node(r, owner_kind, owner_name);
    r.unresolved_references.iter().filter(|x| x.from_node_id == owner.id).map(|x| (x.reference_kind.as_str(), x.reference_name.as_str(), x.line)).collect()
}

// vbnet-bare-member-scope.test.ts:41-55,87-99.
#[test]
fn zit_vbnet_bare_member_scope_preconditions() {
    let r = extract(SOURCE);
    assert_eq!(refs(&r, NodeKind::Class, "UserData"), [("extends", "UserDataBase", 2)]);
    assert_eq!(refs(&r, NodeKind::Method, "SetTagsLimit"), [("calls", "ToString", 4), ("calls", "Refresh", 5), ("calls", "Log", 6)]);
    assert_eq!(refs(&r, NodeKind::Method, "Tick"), [("calls", "Report", 10)]);
}

// vbnet-shared-member-refs.test.ts:44-50,177-192.
#[test]
fn zit_vbnet_shared_member_reference_preconditions() {
    let r = extract(SOURCE);
    assert_eq!(refs(&r, NodeKind::Method, "Run"), [("references", "AppSession.SessionId", 19), ("references", "AppSession.CurrentUser", 20), ("calls", "Console.WriteLine", 21), ("calls", "AppSession.GetGreeting", 21)]);
}

// vbnet-project-ties.test.ts:56-66,122-134; receiver-types.test.ts:416-418.
#[test]
fn zit_vbnet_project_and_receiver_call_preconditions() {
    let r = extract(SOURCE);
    assert_eq!(refs(&r, NodeKind::Method, "Apply"), [("instantiates", "ColorHSL", 26), ("calls", "_backColor.AddLuminance", 27), ("calls", "backgroundColor.AddLuminance", 29), ("calls", "FrameServerFactory.Create", 31)]);
}

// vbnet-std-methods.test.ts:28-34,67-70.
#[test]
fn zit_vbnet_standard_method_call_precondition() {
    let r = extract(SOURCE);
    assert_eq!(refs(&r, NodeKind::Method, "IsInputSupported"), [("calls", "supported.Contains", 37)]);
}
