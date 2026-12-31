// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal};

fn links(statement: &str) -> Option<Vec<String>> {
    let source = format!("program P;\nbegin\n  {statement};\nend.");
    with_pascal(&source, |ctx, root| ctx.pascal_chain_links(find(root, "exprDot", 0)))
}

fn names(names: &[&str]) -> Option<Vec<String>> {
    Some(names.iter().map(|name| name.to_string()).collect())
}

// tree-sitter.ts:9706-9721: names head first through calls and dereferences; `None` through an index or parentheses.
#[test]
fn links_through_calls_and_dereferences_only() {
    assert_eq!(links("Logger.TLog.Create().Write"), names(&["Logger", "TLog", "Create", "Write"]));
    assert_eq!(links("GetPanel(1).Series"), names(&["GetPanel", "Series"]));
    assert_eq!(links("a^.Copy"), names(&["a", "Copy"]));
    assert_eq!(links("Items[0].Series.Clear"), None);
    assert_eq!(links("(Y).Go"), None);
}
