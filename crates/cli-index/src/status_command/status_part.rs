#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StatusPart {
    Index,
    Counts,
    Files,
    Changes,
    Store,
    Worktree,
    Lineage,
    LayerBuild,
    IndexSync,
    IndexState,
}

impl StatusPart {
    pub(super) fn late_builder<'a>(keys: &'a [&'a str]) -> impl Iterator<Item = Self> + 'a {
        [Self::LayerBuild, Self::IndexSync].into_iter().filter(move |part| keys.contains(&part.json_keys()[0]))
    }

    pub(crate) fn text_name(self) -> &'static str {
        match self {
            Self::Index => "index format and state",
            Self::Counts => "counts",
            Self::Files => "file health",
            Self::Changes => "changes on disk",
            Self::Store => "index file",
            Self::Worktree => "worktree check",
            Self::Lineage => "lineage",
            Self::LayerBuild => "layer build",
            Self::IndexSync => "index sync",
            Self::IndexState => "index state",
        }
    }

    pub(crate) fn json_keys(self) -> &'static [&'static str] {
        match self {
            Self::Index => &["builtWithVersion", "builtWithExtractionVersion", "state"],
            Self::Counts => &[
                "fileCount", "nodeCount", "edgeCount", "nodesByKind", "languages", "filesByLanguage",
                "parsedFilesByLanguage", "unparsedLanguages", "pendingRefs",
            ],
            Self::Files => &[
                "reindexRecommended", "frameworksChangedSinceIndex", "filesNeedingReindex", "filesWithParseErrors",
            ],
            Self::Changes => &["pendingChanges"],
            Self::Store => &[
                "lastIndexed", "dbSizeBytes", "walSizeBytes", "backend", "journalMode", "rebuildInProgress",
            ],
            Self::Worktree => &["worktreeMismatch"],
            Self::Lineage => &["lineage"],
            Self::LayerBuild => &["layerBuild"],
            Self::IndexSync => &["indexSync"],
            Self::IndexState => &["indexState"],
        }
    }
}
