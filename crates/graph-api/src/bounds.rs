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

/// Graph and metadata reads available from an open project.
pub trait ProjectGraph: IndexRead + NodeEdges + LayerStamps + IndexStatusReads + FailedReferenceReads {}

impl<T: IndexRead + LayerStamps + IndexStatusReads + FailedReferenceReads + ?Sized> ProjectGraph for T {}

/// Read nodes and their incident edges together.
pub trait NodeEdges: NodeReads + EdgeReads {}

impl<T: NodeReads + EdgeReads + ?Sized> NodeEdges for T {}
