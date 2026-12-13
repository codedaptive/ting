// The compatibility facade binds the same signatures to its original row and error types.
#[doc(hidden)]
#[macro_export]
macro_rules! graph_sync {
    ($emit:ident) => {
        $emit! {
            /// Park, reopen, replace or remove references.
            pub trait ReferenceWrites {
                fn park_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, GraphError>;
                fn delete_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, GraphError>;
                fn requeue_parked_references(&self, names: Option<&[&str]>) -> Result<usize, GraphError>;
                fn requeue_parked_references_by_language(
                    &self,
                    language: Language,
                    segments: Option<&[&str]>,
                ) -> Result<(usize, BTreeSet<String>), GraphError>;
                fn requeue_retryable_parked_references(
                    &self,
                    names: &[&str],
                    per_name_ceiling: usize,
                    per_module_ceiling: usize,
                ) -> Result<usize, GraphError>;
                fn replace_edges_by_key_with_references(
                    &self,
                    edge_keys: &[EdgeKey],
                    references: &[UnresolvedReference],
                ) -> Result<usize, GraphError>;
            }

            /// Page through the segment vocabulary.
            pub trait SegmentVocabReads {
                /// At most `limit` `(segment, name)` pairs after `after`, in `(segment, name)` order; see
                /// `Store::name_segment_vocab_after`.
                fn name_segment_vocab_after(
                    &self,
                    after: Option<(&str, &str)>,
                    limit: usize,
                ) -> Result<Vec<(String, String)>, GraphError>;
            }

            /// Count documents and tokens outside shadowed paths.
            pub trait StatsReads {
                /// Live nodes of this layer whose file_path is NOT in `shadowed` (empty: every live node), and their tokens.
                fn search_totals(&self, shadowed: &[&str]) -> Result<SearchTotals, GraphError>;
                /// One entry per distinct term given: how many of those nodes have that exact token.
                fn term_document_counts(&self, terms: &[&str], shadowed: &[&str]) -> Result<BTreeMap<String, u64>, GraphError>;
                /// One entry per distinct prefix given: how many of those nodes have at least one token that starts with it
                /// (a node with several such tokens counts once). The empty prefix counts nodes with any token.
                fn prefix_document_counts(&self, prefixes: &[&str], shadowed: &[&str])
                    -> Result<BTreeMap<String, u64>, GraphError>;
            }

            /// Read the names, references and synthesis state needed for sync.
            pub trait SyncReads {
                /// See `Store::metadata`.
                fn metadata(&self, key: &str) -> Result<Option<String>, GraphError>;
                /// See `Store::distinct_node_names`.
                fn distinct_node_names(&self) -> Result<Vec<String>, GraphError>;
                /// See `Store::pending_references_in_files_after`.
                fn pending_references_in_files_after(
                    &self,
                    files: &[String],
                    after: i64,
                    limit: usize,
                    prerequisites: Option<bool>,
                ) -> Result<Vec<UnresolvedReference>, GraphError>;
                /// See `Store::has_synthesized_edges_touching_file`.
                fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool, GraphError>;
                /// See `Store::was_synthesis_input`.
                fn was_synthesis_input(&self, path: &str) -> Result<bool, GraphError>;
            }

            /// Replace the synthesized edges and their input paths.
            pub trait SynthesisWrites {
                fn replace_synthesized_edges(
                    &self,
                    edges: &[Edge],
                    input_files: &[&str],
                ) -> Result<SynthesisReplaceReport, GraphError>;
            }

            /// Read matching top-level signatures.
            pub trait TopLevelSignatureReads {
                /// The signature of each node whose kind is one of `kinds`, whose language is one of `languages`, that is top
                /// level (`qualified_name == name`) and whose signature holds at least one of `names` as a case-sensitive
                /// substring; a node with no signature is never answered. Ordered by kind (its stored text), file path, start
                /// line and id, ascending and byte-wise. The fork's `getTopLevelSignaturesMentioning` has no `ORDER BY` and
                /// answers in scan order; its only caller asks whether any signature matches, so the order never changes that
                /// caller's answer. Any of the three lists empty answers nothing.
                fn top_level_signatures_mentioning(
                    &self,
                    kinds: &[NodeKind],
                    languages: &[Language],
                    names: &[&str],
                ) -> Result<Vec<String>, GraphError>;
            }
        }
    };
}
