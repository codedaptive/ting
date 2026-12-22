// codechi:test zut
use super::config_value;

#[test]
fn parses_the_whole_config() {
    for (text, expected) in [
        (None, Ok(None)),
        (Some(" # blank\n"), Ok(None)),
        (Some("savings_line=true # yes"), Ok(Some(true))),
        (Some("savings_line=true\n savings_line = false"), Ok(Some(false))),
        (Some("savings_line=true\nstats=true"), Err("ccting: ignoring ~/.config/ccting/config.toml: unknown key stats".into())),
        (Some("\nsavings_line=1"), Err("ccting: ignoring ~/.config/ccting/config.toml: line 2 does not parse".into())),
        (Some("bad key=true"), Err("ccting: ignoring ~/.config/ccting/config.toml: line 1 does not parse".into())),
    ] {
        assert_eq!(config_value(text, "savings_line"), expected, "{text:?}");
    }
}
