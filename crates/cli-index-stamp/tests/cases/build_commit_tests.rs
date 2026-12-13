use cli_index_stamp::build_commit;

#[test]
fn zut_build_commit_picks_env_then_short_head_then_unknown() {
    let head = "0123456789abcdef0123456789abcdef01234567";
    let cases: [(&str, Option<&str>, Option<&str>, &str); 6] = [
        ("env wins over head", Some("release-7"), Some(head), "release-7"),
        ("empty env falls to head", Some(""), Some(head), "0123456789ab"),
        ("40-hex head is cut to 12", None, Some(head), "0123456789ab"),
        ("short head is kept whole", None, Some("abc123"), "abc123"),
        ("no env and no head", None, None, "unknown"),
        ("empty head", None, Some(""), "unknown"),
    ];
    for (name, env, head, expected) in cases {
        assert_eq!(build_commit(env, head), expected, "{name}");
    }
}
