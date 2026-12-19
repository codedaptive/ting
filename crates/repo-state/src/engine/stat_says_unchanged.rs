use ::source_files::SourceStat;

pub(super) fn stat_says_unchanged(recorded: Option<SourceStat>, indexed_at: i64, current: SourceStat) -> bool {
    recorded.is_some_and(|stat| {
        stat.modified_at != 0 && stat == current && indexed_at.saturating_sub(stat.modified_at) >= 1000
    })
}
