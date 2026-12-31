// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{routine_type_verdict, PascalMemo};
use ::shared::NodeKind;

const TYPES: &str = "  TOnLog = procedure(Msg: string) of object;
  TFormatter = TFunc<Exception, string>;
  TCount = Integer;
  THandler = { a callback }
    reference to procedure;
  TWidget = class
  TSetParams<T: class> = class
";

#[test]
fn zut_routine_type_verdict() {
    let ctx = project(
        &[("u.pas", TYPES)],
        vec![
            pnode("on_log", NodeKind::TypeAlias, "TOnLog", "TOnLog", "u.pas", 1),
            pnode("formatter", NodeKind::TypeAlias, "TFormatter", "TFormatter", "u.pas", 2),
            pnode("count", NodeKind::TypeAlias, "TCount", "TCount", "u.pas", 3),
            pnode("handler", NodeKind::TypeAlias, "THandler", "THandler", "u.pas", 4),
            pnode("widget", NodeKind::Class, "TWidget", "TWidget", "u.pas", 6),
            pnode("set_params", NodeKind::Class, "TSetParams<T: class>", "TSetParams", "u.pas", 7),
        ],
    );
    let memo = PascalMemo::default();
    let rows = [
        ("procedure of object", Some(true)),
        ("Reference To function: Integer", Some(true)),
        ("TOnLog;", Some(true)),
        ("TFormatter", Some(true)),
        ("TCount", Some(false)),
        ("THandler read FHandler;", Some(true)),
        ("TWidget", Some(false)),
        ("TSetParams", Some(false)),
        ("TNotifyEvent", Some(true)),
        ("TProc<Integer>", Some(true)),
        ("Integer", Some(false)),
        ("System.Boolean", Some(false)),
        ("TStringList", None),
        ("array of TFoo", None),
        ("", None),
    ];
    for (text, expected) in rows {
        assert_eq!(routine_type_verdict(text, 0, &ctx, &memo), expected, "{text}");
    }
}
