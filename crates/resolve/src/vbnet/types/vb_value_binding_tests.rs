// codechi:test zit
use super::{vb_value_binding, VbBinding, VbType};

fn typed(name: &str) -> VbBinding {
    VbBinding::Type(VbType { name: name.to_string(), ..VbType::default() })
}

fn call(receiver: Option<&str>, member: &str) -> VbBinding {
    VbBinding::Call { receiver: receiver.map(str::to_string), member: member.to_string() }
}

// Fork vbnet-receivers.ts:85-90, 304-334.
#[test]
fn zut_vb_value_binding_reads_what_an_initializer_is() {
    let rows = [
        ("New Foo(1, 2)", typed("Foo")),
        ("new Foo()", typed("Foo")),
        ("New", call(None, "New")),
        ("DirectCast(o, Bar)", typed("Bar")),
        ("TryCast(o, Bar())", VbBinding::Type(VbType { name: "Bar".to_string(), array: true, ..VbType::default() })),
        ("CType(o)", VbBinding::Unknown),
        ("\"\"", typed("String")),
        ("$\"\" & x", typed("String")),
        ("CInt(x)", typed("Integer")),
        ("CStr (x)", typed("String")),
        // fork bug, kept: a conversion function written in lower case is matched with case, so it reads as a call.
        ("cint(x)", call(None, "cint")),
        ("CFoo(x)", call(None, "CFoo")),
        ("obj.GetString(1)", call(Some("obj"), "GetString")),
        ("Me.Member", call(Some("Me"), "Member")),
        ("Member", call(None, "Member")),
        ("  obj.Get() : x = 1", call(Some("obj"), "Get")),
        ("obj.A(1).B", VbBinding::Unknown),
        ("obj.A(1", VbBinding::Unknown),
        ("a + b", VbBinding::Unknown),
        ("1", VbBinding::Unknown),
    ];
    for (expr, want) in rows {
        assert_eq!(vb_value_binding(expr), want, "{expr}");
    }
}
