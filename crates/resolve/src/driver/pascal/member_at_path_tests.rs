// codechi:test rit
use super::pascal_fixture::{pnode, pref, project};
use super::{member_at_path, PascalMemo};
use ::shared::{Node, NodeKind};

const UNIT: &str = "  TLog = class
    procedure Write;
    constructor Create;
  end;
  TProvider = class
    property Value: Integer read FValue;
    function Get: TLog;
  end;
  TConsumer = class
    FProvider: TProvider;
  end;
  TPlain = class
    procedure Go;
  end;
";

#[test]
fn zut_member_at_path() {
    let consumer = pnode("consumer", NodeKind::Class, "TConsumer", "TConsumer", "u.pas", 9);
    let get = Node {
        signature: Some(": TLog".into()),
        ..pnode("get", NodeKind::Method, "Get", "TProvider::Get", "u.pas", 7)
    };
    let ctx = project(
        &[("u.pas", UNIT), ("utils.pas", ""), ("mormot.core.os.pas", "")],
        vec![
            pnode("log", NodeKind::Class, "TLog", "TLog", "u.pas", 1),
            pnode("write", NodeKind::Method, "Write", "TLog::Write", "u.pas", 2),
            pnode("create", NodeKind::Method, "Create", "TLog::Create", "u.pas", 3),
            pnode("provider", NodeKind::Class, "TProvider", "TProvider", "u.pas", 5),
            pnode("value", NodeKind::Property, "Value", "TProvider::Value", "u.pas", 6),
            get,
            consumer.clone(),
            pnode("fprovider", NodeKind::Field, "FProvider", "TConsumer::FProvider", "u.pas", 10),
            pnode("plain", NodeKind::Class, "TPlain", "TPlain", "u.pas", 12),
            pnode("go", NodeKind::Method, "Go", "TPlain::Go", "u.pas", 13),
            pnode("utils", NodeKind::Module, "Utils", "Utils", "utils.pas", 1),
            pnode("helper", NodeKind::Function, "Helper", "Helper", "utils.pas", 3),
            pnode("os", NodeKind::Module, "mormot.core.os", "mormot.core.os", "mormot.core.os.pas", 1),
            pnode("tick", NodeKind::Function, "GetTickCount64", "GetTickCount64", "mormot.core.os.pas", 3),
        ],
    );
    let memo = PascalMemo::default();
    let rows: [(&[&str], Option<(&str, bool)>); 11] = [
        (&["FProvider", "Value"], Some(("value", false))),
        (&["FProvider", "Get", "Write"], Some(("write", false))),
        (&["TLog", "Create", "Write"], Some(("write", false))),
        (&["TPlain", "Create", "Go"], Some(("go", false))),
        (&["TPlain", "Make", "Go"], None),
        (&["Utils", "Helper"], Some(("helper", true))),
        (&["mormot", "core", "os", "GetTickCount64"], Some(("tick", true))),
        (&["Self", "FProvider"], Some(("fprovider", false))),
        (&["FProvider", "Missing"], None),
        (&["Utils", "Missing"], None),
        (&[], None),
    ];
    for (path, expected) in rows {
        let found = member_at_path(path, Some(&consumer), &pref("caller", "u.pas", 20), &ctx, &memo);
        assert_eq!(found.map(|m| (m.node.id, m.unit)), expected.map(|(id, unit)| (id.to_string(), unit)), "{path:?}");
    }
}
