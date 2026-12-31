// codechi:test zut
use super::checkpoint_asks_for_json::checkpoint_asks_for_json;

#[test]
fn zut_checkpoint_asks_for_json() {
    for (words, expected) in [
        ("-j", true),
        ("--fresh -j .", true),
        ("--json", true),
        (".", false),
        ("-- -j", false),
    ] {
        let args: Vec<_> = words.split_whitespace().map(String::from).collect();
        assert_eq!(checkpoint_asks_for_json(&args), expected, "{words}");
    }
}
