// codechi:test zut
use super::ScriptBlock;

#[test]
fn compares_by_every_field() {
    let block = ScriptBlock { attrs: 7..7, content: 8..20, start_line: 3 };
    assert_eq!(block.clone(), block);
    assert_ne!(ScriptBlock { start_line: 4, ..block.clone() }, block);
}
