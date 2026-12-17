// codechi:test rit
use super::pascal_fixture::{pnode, pref, project};
use super::{assigned_routine_type, PascalMemo};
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
fn zut_assigned_routine_type() {
    let log = pnode("log", NodeKind::Class, "TLog", "TLog", "u.pas", 1);
    let consumer = pnode("consumer", NodeKind::Class, "TConsumer", "TConsumer", "u.pas", 6);
    let ctx = project(
        &[("u.pas", UNIT)],
        vec![
            log.clone(),
            pnode("write", NodeKind::Method, "Write", "TLog::Write", "u.pas", 2),
            pnode("on_change", NodeKind::Field, "FOnChange", "TLog::FOnChange", "u.pas", 3),
            pnode("count", NodeKind::Field, "FCount", "TLog::FCount", "u.pas", 4),
            consumer.clone(),
            pnode("flog", NodeKind::Field, "FLog", "TConsumer::FLog", "u.pas", 7),
        ],
    );
    let memo = PascalMemo::default();
    let rows = [
        (":TNotifyEvent", &log, Some(true)),
        (":Integer", &log, Some(false)),
        (":TUnknown", &log, None),
        ("FOnChange", &log, Some(true)),
        ("fcount", &log, Some(false)),
        ("Write", &log, None),
        ("Missing", &log, None),
        ("FLog.FOnChange", &consumer, Some(true)),
        ("FLog.FCount", &consumer, Some(false)),
        ("FLog.Missing", &consumer, None),
    ];
    for (target, cls, expected) in rows {
        let verdict = assigned_routine_type(target, Some(cls), &pref("caller", "u.pas", 20), &ctx, &memo);
        assert_eq!(verdict, expected, "{target}");
    }
}
