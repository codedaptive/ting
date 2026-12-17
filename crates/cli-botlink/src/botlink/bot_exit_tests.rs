// codechi:test zut
use super::BotExit;

#[test]
fn the_codes_are_the_spec_table() {
    assert_eq!(BotExit::Ok as i32, 0);
    assert_eq!(BotExit::Transport as i32, 1);
    assert_eq!(BotExit::ToolError as i32, 2);
    assert_eq!(BotExit::Usage as i32, 64);
}
