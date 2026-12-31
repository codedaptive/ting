// codechi:test zut
use super::stats_command;
use cli_support::UNICODE_GLYPHS;
use std::path::Path;

#[test]
fn stats_help_is_local() {
    for flag in ["-h", "--help"] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = stats_command(&[flag.into()], Path::new("/unused"), &UNICODE_GLYPHS, &mut out, &mut err);
        assert_eq!(code, 0);
        assert!(err.is_empty());
        let text = String::from_utf8(out).unwrap();
        for token in ["stats [options]", "--since", "--json", "--help", "~/.local/state/ccting/savings.jsonl"] {
            assert!(text.contains(token), "{flag}: {token}");
        }
    }
}
