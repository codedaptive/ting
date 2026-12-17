// codechi:test rit
use super::parse_stats_args;

#[test]
fn stats_options() {
    for (words, expected) in [
        ("", Ok(Some((604_800, false)))),
        ("-j --since 24h", Ok(Some((86_400, true)))),
        ("--since 2d --json", Ok(Some((172_800, true)))),
        ("-h", Ok(None)),
        ("--help", Ok(None)),
        ("--since", Err("invalid --since value '': use <n>d or <n>h".into())),
        ("--since 3m", Err("invalid --since value '3m': use <n>d or <n>h".into())),
        ("--since -1d", Err("invalid --since value '-1d': use <n>d or <n>h".into())),
    ] {
        let args: Vec<_> = words.split_whitespace().map(String::from).collect();
        assert_eq!(parse_stats_args(&args), expected, "{words}");
    }
}
