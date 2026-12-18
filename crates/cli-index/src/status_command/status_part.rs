#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StatusPart {
    Counts,
    Files,
    Changes,
    LayerBuild,
    IndexSync,
}

impl StatusPart {
    pub(crate) fn text_name(self) -> &'static str {
        match self {
            Self::Counts => "counts",
            Self::Files => "file health",
            Self::Changes => "changes on disk",
            Self::LayerBuild => "layer build",
            Self::IndexSync => "index sync",
        }
    }

    pub(crate) fn json_keys(self) -> &'static [&'static str] {
        match self {
            Self::Counts => &[
                "fileCount", "nodeCount", "edgeCount", "nodesByKind", "languages", "filesByLanguage",
                "parsedFilesByLanguage", "unparsedLanguages", "pendingRefs",
            ],
            Self::Files => &[
                "reindexRecommended", "frameworksChangedSinceIndex", "filesNeedingReindex", "filesWithParseErrors",
            ],
            Self::Changes => &["pendingChanges"],
            Self::LayerBuild => &["layerBuild"],
            Self::IndexSync => &["indexSync"],
        }
    }
}
