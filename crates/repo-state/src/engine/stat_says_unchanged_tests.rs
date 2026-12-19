// codechi:test zut
use super::stat_says_unchanged::stat_says_unchanged;
use ::source_files::SourceStat;

#[test]
fn zut_stat_says_unchanged_only_for_non_racy_matches() {
    let stat = |size, modified_at| SourceStat { size, modified_at };
    for (label, recorded, indexed_at, current, expected) in [
        ("match", Some(stat(10, 2000)), 7000, stat(10, 2000), true),
        ("size differs", Some(stat(10, 2000)), 7000, stat(11, 2000), false),
        ("mtime differs", Some(stat(10, 2000)), 7000, stat(10, 2001), false),
        ("no record", None, 7000, stat(10, 2000), false),
        ("zero mtime", Some(stat(10, 0)), 7000, stat(10, 0), false),
        ("racy", Some(stat(10, 2000)), 2999, stat(10, 2000), false),
        ("one second", Some(stat(10, 2000)), 3000, stat(10, 2000), true),
    ] {
        assert_eq!(stat_says_unchanged(recorded, indexed_at, current), expected, "{label}");
    }
}
