// codechi:test zit
use super::test_transport::canned;
use super::{bot_failure, bot_list, BotExit};
use serde_json::json;

#[test]
fn one_page_is_printed_as_the_result_object() {
    let tools = json!([{"name": "explore", "inputSchema": {"type": "object"}}]);
    let (mut transport, sent) =
        canned(vec![Ok(Some(json!({"id": 1, "result": {"tools": tools}})))]);
    let outcome = bot_list(&mut transport);
    assert_eq!(outcome.exit, BotExit::Ok);
    assert_eq!(outcome.stdout, Some(json!({"tools": tools})));
    assert_eq!(
        sent.borrow()[0],
        (
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}}),
            false
        )
    );
}

#[test]
fn cursors_are_followed_and_the_pages_combined_until_an_empty_one() {
    let (mut transport, sent) = canned(vec![
        Ok(Some(
            json!({"result": {"tools": [{"name": "a"}], "nextCursor": "p2"}}),
        )),
        Ok(Some(
            json!({"result": {"tools": [{"name": "b"}], "nextCursor": ""}}),
        )),
    ]);
    let outcome = bot_list(&mut transport);
    assert_eq!(
        outcome.stdout,
        Some(json!({"tools": [{"name": "a"}, {"name": "b"}]}))
    );
    assert_eq!(sent.borrow()[1].0["params"], json!({"cursor": "p2"}));
    assert_eq!(sent.borrow()[1].0["id"], json!(2));
}

#[test]
fn a_failed_page_or_endless_cursors_exit_1() {
    let (mut transport, _) = canned(vec![Err("gone".into())]);
    assert_eq!(
        bot_list(&mut transport),
        bot_failure(BotExit::Transport, "gone")
    );

    let endless = (0..65)
        .map(|_| {
            Ok(Some(
                json!({"result": {"tools": [], "nextCursor": "again"}}),
            ))
        })
        .collect();
    let (mut transport, sent) = canned(endless);
    assert_eq!(
        bot_list(&mut transport),
        bot_failure(
            BotExit::Transport,
            "tools/list did not terminate within 64 pages"
        )
    );
    assert_eq!(sent.borrow().len(), 64);
}
