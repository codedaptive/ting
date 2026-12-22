// codechi:test zut
use super::help;

#[test]
fn usage_and_options() {
    let text = help();
    assert_eq!(text.lines().next(), Some("Usage: ccting stats [options]"));
    for option in ["--since <duration>", "-j, --json", "-h, --help"] {
        assert!(text.contains(option), "{option}");
    }
}
