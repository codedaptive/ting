// The compatibility facade binds the same signatures to its original row and error types.
#[doc(hidden)]
#[macro_export]
macro_rules! graph_layers {
    ($emit:ident) => {
        $emit! {
            /// Count health categories at distinct paths.
            pub trait FailedParseCountAt {
                /// Of the files rows the layer shows at `paths`, how many its `failed_parse_count` counts. Repeated paths count
                /// once; a path with no row counts nothing.
                fn failed_parse_count_at(&self, paths: &[&str]) -> Result<usize, GraphError>;

                /// Of the files rows the layer shows at `paths`, how many its `no_extractor_count` counts. Repeated paths count
                /// once; a path with no row counts nothing.
                fn no_extractor_count_at(&self, paths: &[&str]) -> Result<usize, GraphError>;

                /// Of the files rows the layer shows at `paths`, how many its `fallback_only_count` counts. Repeated paths count
                /// once; a path with no row counts nothing.
                fn fallback_only_count_at(&self, paths: &[&str]) -> Result<usize, GraphError>;

                /// Of the files rows the layer shows at `paths`, those its `no_extractor_counts_by_extension` counts, by
                /// extension. Repeated paths count once; a path with no row counts nothing.
                fn no_extractor_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, GraphError>;

                /// Of the files rows the layer shows at `paths`, those its `fallback_only_counts_by_extension` counts, by
                /// extension. Repeated paths count once; a path with no row counts nothing.
                fn fallback_only_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, GraphError>;
            }

            /// Read failed references before joining their source nodes.
            pub trait FailedReferencesBase {
                /// The failed references whose name tail is one of `tails`, not paired with any node and not filtered by whether
                /// their from-node exists. Order is not part of the contract.
                fn failed_references_by_tail_unpaired(&self, tails: &[&str]) -> Result<Vec<UnresolvedReference>, GraphError>;

                /// The failed references whose `reference_name` is one of `names` (any kind), not paired with any node and not
                /// filtered by whether their from-node exists. Order is not part of the contract.
                fn failed_references_by_full_name_unpaired(&self, names: &[&str]) -> Result<Vec<UnresolvedReference>, GraphError>;
            }

            /// Read the raw change stamps from top to bottom.
            pub trait LayerStamps {
                /// One `(revision, state, copied_in)` per layer, top layer first: the layer's raw `Store::revision` counter, which
                /// moves on every committed write transaction (a job commits in many), its `LayerState` and its own copied-in
                /// mark. The state and the mark catch a `set_metadata`-style commit to one of the four keys they read
                /// (`INDEXED_AT_COMMIT_KEY`, `WRITE_COUNT_KEY`, `INDEX_INCOMPLETE_KEY`, `COPIED_IN_KEY`), which moves no revision;
                /// a `set_metadata` commit to any other key moves no stamp. Raw: no pin is checked, so a base that moved shows as
                /// a moved stamp rather than an error.
                fn layer_stamps(&self) -> Result<Vec<(u64, LayerState, bool)>, GraphError>;
            }
        }
    };
}
