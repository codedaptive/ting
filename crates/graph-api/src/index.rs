// The compatibility facade binds the same signatures to its original row and error types.
#[doc(hidden)]
#[macro_export]
macro_rules! graph_index {
    ($emit:ident) => {
        $emit! {
            /// Set a metadata value and its update time.
            pub trait MetadataWrites {
                fn set_metadata(&self, key: &str, value: &str, updated_at: i64) -> Result<(), GraphError>;
            }

            /// Look up symbols by identity, location or name.
            pub trait NodeReads {
                fn node_by_id(&self, id: &str) -> Result<Option<Node>, GraphError>;
                fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, GraphError>;
                fn nodes_by_file(&self, file_path: &str) -> Result<Vec<Node>, GraphError>;
                fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, GraphError>;
                fn nodes_by_qualified_name(&self, qualified_name: &str) -> Result<Vec<Node>, GraphError>;
                fn nodes_by_lower_name(&self, name: &str) -> Result<Vec<Node>, GraphError>;
                fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, GraphError>;
                fn nodes_by_name_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<Node>, GraphError>;
                fn nodes_by_name_substring(
                    &self,
                    substring: &str,
                    options: &NameSubstringOptions,
                ) -> Result<Vec<NameSubstringMatch>, GraphError>;
            }

            /// Read pending and failed references.
            pub trait ReferenceReads {
                fn references_from(&self, node_id: &str, kinds: &[ReferenceKind]) -> Result<Vec<UnresolvedReference>, GraphError>;
                fn pending_references_after(
                    &self,
                    after: i64,
                    limit: usize,
                    prerequisites: Option<bool>,
                ) -> Result<Vec<UnresolvedReference>, GraphError>;
                /// The failed references whose name tail is any of `tails`, each paired with its stored from-node; `Store`
                /// answers as `Store::failed_references_named`.
                fn failed_references_named(&self, tails: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, GraphError>;
                /// The failed references of any of `kinds` held by any of `ids`; `Store` answers as
                /// `Store::failed_references_from_nodes`.
                fn failed_references_from_nodes(
                    &self,
                    ids: &[&str],
                    kinds: &[ReferenceKind],
                ) -> Result<Vec<UnresolvedReference>, GraphError>;
            }
        }
    };
}
