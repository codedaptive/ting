// codechi:test zut
use super::*;
#[test]
fn tokens_are_symbol_shaped_deduplicated_and_strip_language_extensions() {
    assert_eq!(
        explore_query_tokens("Alpha.ts, beta::run Alpha.ts a/b.rs [renderThing]").unwrap(),
        ["Alpha", "beta::run", "renderThing"]
    );
}
