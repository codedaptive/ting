// codechi:test zit
use super::{vb_binding_on, VbBinding, VbType};

fn typed(name: &str, array: bool) -> Option<VbBinding> {
    Some(VbBinding::Type(VbType { name: name.to_string(), array, ..VbType::default() }))
}

// Fork vbnet-receivers.ts:80-83, 97-98, 214-302.
#[test]
fn zut_vb_binding_on_reads_what_a_line_binds_a_name_to() {
    let each = |c: &str| Some(VbBinding::Each { collection: c.to_string() });
    let rows = [
        ("Dim x As T", "x", typed("T", false)),
        ("Dim X As T", "x", typed("T", false)),
        ("ByVal x As T", "x", typed("T", false)),
        ("Catch ex As IOException", "ex", typed("IOException", false)),
        ("x As New T(1)", "x", typed("T", false)),
        ("x As New T()", "x", typed("T", false)),
        ("Dim x() As T", "x", typed("T", true)),
        ("Dim x As New", "x", Some(VbBinding::Unknown)),
        ("Dim a, b As T", "a", typed("T", false)),
        ("Dim name$", "name", typed("String", false)),
        ("Dim name$(3)", "name", typed("String", true)),
        ("Dim a$(3)b", "a", typed("String", false)),
        ("ByVal n%, ByRef m&", "m", typed("Long", false)),
        ("For i% = 0 To 9", "i", typed("Integer", false)),
        ("Dim x = New T(1)", "x", typed("T", false)),
        ("Dim x = CStr(y)", "x", typed("String", false)),
        ("Dim x = obj.GetString(1)", "x", Some(VbBinding::Call { receiver: Some("obj".to_string()), member: "GetString".to_string() })),
        ("Dim x == 1", "x", None),
        ("For Each c In controls.OfType(Of ButtonLabel)", "c", typed("ButtonLabel", false)),
        ("For Each s In items.Cast(Of String)()", "s", typed("String", false)),
        ("For Each u In users", "u", each("users")),
        ("For Each u In GetUsers()", "u", Some(VbBinding::Unknown)),
        ("Function F(x As T)", "F", None),
        ("Function F() As T", "F", None),
        ("Function F(x As T)", "x", typed("T", false)),
        ("x = o.x As Foo", "x", None),
        ("x.Run()", "x", None),
        ("Dim y = x.Run()", "x", None),
        ("Dim xs As T", "x", None),
        ("Dim y As T", "x", None),
        ("Catch ex", "ex", Some(VbBinding::Unknown)),
        ("For i = 0 To 9", "i", Some(VbBinding::Unknown)),
        ("Dim f = Function(ByVal v) v * 2", "v", Some(VbBinding::Unknown)),
    ];
    for (code, name, want) in rows {
        assert_eq!(vb_binding_on(code, name), want, "{code} / {name}");
    }
}
