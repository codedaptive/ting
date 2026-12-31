// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{match_parenless_ref, PascalMemo};
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind};
use serde_json::json;

const UNIT: &str = "unit U;
interface
type
  TLog = class
    procedure Write;
    function Count: Integer;
    procedure Notify(Sender: TObject);
    constructor Make(A: Integer);
    FOnChange: TNotifyEvent;
    function Handler: TNotifyEvent;
    FValue: Integer;
  end;
  TConsumer = class
    FLog: TLog;
    procedure Run;
    procedure Stop;
  end;
implementation
procedure TConsumer.Run;
begin
end;
end.
";

#[test]
fn zut_match_parenless_ref() {
    let signed = |node: Node, signature: &str| Node { signature: Some(signature.into()), ..node };
    let ctx = project(
        &[("u.pas", UNIT)],
        vec![
            pnode("log", NodeKind::Class, "TLog", "TLog", "u.pas", 4),
            pnode("write", NodeKind::Method, "Write", "TLog::Write", "u.pas", 5),
            pnode("count", NodeKind::Method, "Count", "TLog::Count", "u.pas", 6),
            signed(pnode("notify", NodeKind::Method, "Notify", "TLog::Notify", "u.pas", 7), "(Sender: TObject)"),
            signed(pnode("make", NodeKind::Method, "Make", "TLog::Make", "u.pas", 8), "(A: Integer)"),
            pnode("on_change", NodeKind::Field, "FOnChange", "TLog::FOnChange", "u.pas", 9),
            Node {
                return_type: Some("TNotifyEvent".into()),
                ..pnode("handler", NodeKind::Method, "Handler", "TLog::Handler", "u.pas", 10)
            },
            pnode("value", NodeKind::Field, "FValue", "TLog::FValue", "u.pas", 11),
            pnode("consumer", NodeKind::Class, "TConsumer", "TConsumer", "u.pas", 13),
            pnode("flog", NodeKind::Field, "FLog", "TConsumer::FLog", "u.pas", 14),
            pnode("run", NodeKind::Method, "Run", "TConsumer::Run", "u.pas", 15),
            pnode("stop", NodeKind::Method, "Stop", "TConsumer::Stop", "u.pas", 16),
        ],
    );
    let memo = PascalMemo::default();
    let (calls, pointer) = (EdgeKind::Calls, EdgeKind::References);
    let rows = [
        ("{call@TLog}.Write", Some(("write", calls))),
        ("{call@TLog}.write", Some(("write", calls))),
        ("{read@TLog}.Write", Some(("write", pointer))),
        ("{recv@TLog}.Write", None),
        ("{read@TLog}.Count", Some(("count", calls))),
        ("{ref@TLog}.Count", Some(("count", pointer))),
        ("{call@TLog}.Notify", None),
        ("{read@TLog}.Notify", Some(("notify", pointer))),
        ("{read@TLog}.Make", None),
        ("{read@TLog}.FValue", None),
        ("{read=:TNotifyEvent@TLog}.Count", Some(("count", pointer))),
        ("{read=:TNotifyEvent@TLog}.Handler", Some(("handler", calls))),
        ("{ref=:Integer@TLog}.Count", Some(("count", calls))),
        ("{call}.Stop", Some(("stop", calls))),
        ("{call}.FLog.Write", Some(("write", calls))),
        ("{args}.FLog.FOnChange", Some(("on_change", calls))),
        ("{call}.FLog.FOnChange", None),
        ("Stop", None),
    ];
    for (name, expected) in rows {
        let r = uref("run", name, EdgeKind::References.into(), "u.pas", Language::Pascal, 20);
        let found = match_parenless_ref(&r, &ctx, &memo).map(|m| {
            let fn_ref = m.metadata.as_ref().and_then(|meta| meta.get("fnRef").cloned());
            (m.target_node_id, m.edge_kind, m.resolved_by, m.confidence, fn_ref)
        });
        let expected = expected.map(|(id, kind)| {
            let fn_ref = (kind == EdgeKind::References).then(|| json!(true));
            (id.to_string(), Some(kind), ResolvedBy::InstanceMethod, 0.9, fn_ref)
        });
        assert_eq!(found, expected, "{name}");
    }
}
