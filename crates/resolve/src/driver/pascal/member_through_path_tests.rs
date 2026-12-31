// codechi:test rit
use super::pascal_fixture::{pnode, pref, project};
use super::{member_through_path, PascalMemo};
use ::resolve_base::types::ResolvedBy;
use ::shared::NodeKind;

const UNIT: &str = "  TLog = class
    procedure Write;
    FOnChange: TNotifyEvent;
    FCount: Integer;
  end;
  TConsumer = class
    FLog: TLog;
  end;
";

#[test]
fn zut_member_through_path() {
    let consumer = pnode("consumer", NodeKind::Class, "TConsumer", "TConsumer", "u.pas", 6);
    let ctx = project(
        &[("u.pas", UNIT), ("utils.pas", "")],
        vec![
            pnode("log", NodeKind::Class, "TLog", "TLog", "u.pas", 1),
            pnode("write", NodeKind::Method, "Write", "TLog::Write", "u.pas", 2),
            pnode("on_change", NodeKind::Field, "FOnChange", "TLog::FOnChange", "u.pas", 3),
            pnode("count", NodeKind::Field, "FCount", "TLog::FCount", "u.pas", 4),
            consumer.clone(),
            pnode("flog", NodeKind::Field, "FLog", "TConsumer::FLog", "u.pas", 7),
            pnode("utils", NodeKind::Module, "Utils", "Utils", "utils.pas", 1),
            pnode("helper", NodeKind::Function, "Helper", "Helper", "utils.pas", 3),
        ],
    );
    let memo = PascalMemo::default();
    let rows: [(&[&str], bool, Option<(&str, ResolvedBy)>); 7] = [
        (&["FLog", "Write"], false, Some(("write", ResolvedBy::InstanceMethod))),
        (&["FLog", "FOnChange"], true, Some(("on_change", ResolvedBy::InstanceMethod))),
        (&["FLog", "FOnChange"], false, None),
        (&["FLog", "FCount"], true, None),
        (&["Utils", "Helper"], false, Some(("helper", ResolvedBy::Import))),
        (&["FLog", "Missing"], true, None),
        (&["FLog"], false, None),
    ];
    for (path, holds_routine, expected) in rows {
        let found = member_through_path(path, Some(&consumer), &pref("caller", "u.pas", 20), holds_routine, &ctx, &memo);
        assert_eq!(
            found.map(|f| (f.node.id, f.resolved_by, f.confidence)),
            expected.map(|(id, by)| (id.to_string(), by, 0.9)),
            "{path:?} {holds_routine}"
        );
    }
}
