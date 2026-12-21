// codechi:test zut
use super::content_memo::ContentMemo;
use super::disk_content_hash::DiskContent;
use ::source_files::SourceStat;

#[test]
fn trusts_only_matching_nonzero_stats_after_one_second() {
    for (mtime, size, current, trusted) in [
        (1000, 3, 1000, true),
        (1001, 3, 1001, false),
        (0, 3, 0, false),
        (1000, 4, 1000, false),
        (1000, 3, 999, false),
    ] {
        let entry = DiskContent {
            stat: SourceStat { size: 3, modified_at: mtime },
            hashed_at: 2000,
            hash: None,
        };
        let memo = ContentMemo([("a.ts".into(), entry)].into());
        let now = SourceStat { size, modified_at: current };
        assert_eq!(memo.lookup("a.ts", now).is_some(), trusted, "{now:?}");
    }
}
