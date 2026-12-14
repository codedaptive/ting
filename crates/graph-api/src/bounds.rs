use super::*;

/// All the reads of a searchable graph.
pub trait IndexRead:
    IndexLayer + NodeReads + EdgeReads + FileReads + ReferenceReads + CountReads + CatalogReads + StatsReads + SyncReads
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
            + SyncReads
            + ?Sized,
    > IndexRead for T
{
}

/// All graph writes keyed by path, name or identity.
pub trait IndexWrite: FileWrites + EdgeWrites + ReferenceWrites + MetadataWrites + SynthesisWrites {}

impl<T: FileWrites + EdgeWrites + ReferenceWrites + MetadataWrites + SynthesisWrites + ?Sized> IndexWrite for T {}

/// A graph that can serve as the base of another layer.
pub trait OverlayBase:
    IndexRead
    + SegmentVocabReads
    + TopLevelSignatureReads
    + Send
    + Sync
    + LayerDepth
    + LayeredRowIds
    + LayerStamps
    + TopLevelSignatureNodes
    + FailedParseCountAt
    + FailedReferencesBase
{
}
