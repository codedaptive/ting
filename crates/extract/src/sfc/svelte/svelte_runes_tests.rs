// codechi:test zut
use super::SVELTE_RUNES;

#[test]
fn every_rune_is_a_dollar_name() {
    assert!(SVELTE_RUNES.iter().all(|r| r.starts_with('$')));
    assert!(SVELTE_RUNES.contains(&"$state") && SVELTE_RUNES.contains(&"$snippet"));
}
