use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use resolve_pascal_outline::PascalMemo;
use resolve_pascal_parenless::match_parenless_ref;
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
    let mut ctx = context_of(vec![
        node("log", NodeKind::Class, "TLog", "TLog", "u.pas", Language::Pascal, 4),
        node("write", NodeKind::Method, "Write", "TLog::Write", "u.pas", Language::Pascal, 5),
        node("count", NodeKind::Method, "Count", "TLog::Count", "u.pas", Language::Pascal, 6),
        signed(
            node("notify", NodeKind::Method, "Notify", "TLog::Notify", "u.pas", Language::Pascal, 7),
            "(Sender: TObject)",
        ),
        signed(node("make", NodeKind::Method, "Make", "TLog::Make", "u.pas", Language::Pascal, 8), "(A: Integer)"),
        node("on_change", NodeKind::Field, "FOnChange", "TLog::FOnChange", "u.pas", Language::Pascal, 9),
        Node {
            return_type: Some("TNotifyEvent".into()),
            ..node("handler", NodeKind::Method, "Handler", "TLog::Handler", "u.pas", Language::Pascal, 10)
        },
        node("value", NodeKind::Field, "FValue", "TLog::FValue", "u.pas", Language::Pascal, 11),
        node("consumer", NodeKind::Class, "TConsumer", "TConsumer", "u.pas", Language::Pascal, 13),
        node("flog", NodeKind::Field, "FLog", "TConsumer::FLog", "u.pas", Language::Pascal, 14),
        node("run", NodeKind::Method, "Run", "TConsumer::Run", "u.pas", Language::Pascal, 15),
        node("stop", NodeKind::Method, "Stop", "TConsumer::Stop", "u.pas", Language::Pascal, 16),
    ]);
    ctx.add_file("u.pas", UNIT);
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
