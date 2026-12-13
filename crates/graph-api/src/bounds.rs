#[doc(hidden)]
#[macro_export]
macro_rules! graph_bounds {
    ($rows:path) => {
        /// All the reads of a searchable graph.
        pub trait IndexRead:
            IndexLayer + NodeReads + EdgeReads + FileReads + ReferenceReads + CountReads + CatalogReads + StatsReads
        {
        }

        impl<
                T: IndexLayer
                    + NodeReads
                    + EdgeReads
                    + FileReads
                    + ReferenceReads
                    + CountReads
                    + CatalogReads
                    + StatsReads
                    + ?Sized,
            > IndexRead for T
        {
        }

        /// All graph writes keyed by path, name or identity.
        pub trait IndexWrite: FileWrites + EdgeWrites + ReferenceWrites + MetadataWrites + SynthesisWrites {}

        impl<T: FileWrites + EdgeWrites + ReferenceWrites + MetadataWrites + SynthesisWrites + ?Sized> IndexWrite
            for T
        {
        }

        /// A graph that can serve as the base of another layer.
        pub trait OverlayBase:
            IndexRead
            + SegmentVocabReads
            + SyncReads
            + TopLevelSignatureReads
            + Send
            + Sync
            + LayerDepth
            + $rows
            + LayerStamps
            + TopLevelSignatureNodes
            + FailedParseCountAt
            + FailedReferencesBase
        {
        }
    };
}
