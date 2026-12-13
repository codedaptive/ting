// The compatibility facade binds the same signatures to its original row and error types.
#[doc(hidden)]
#[macro_export]
macro_rules! graph_graph {
    ($emit:ident) => {
        $emit! {
            /// Read catalog pages in ascending row id order.
            pub trait CatalogReads {
                fn node_catalog_after(&self, after_row_id: i64, limit: usize) -> Result<Vec<CatalogNode>, GraphError>;
            }

            /// Count visible rows, omitting empty groups.
            pub trait CountReads {
                fn counts(&self) -> Result<GraphCounts, GraphError>;
                fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, GraphError>;
                fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, GraphError>;
                fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, GraphError>;
                /// `(language, files, parsed)` for each language with at least one file, ordered by the language's text;
                /// `Store` answers as `Store::parsed_file_counts`.
                fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, GraphError>;
            }

            /// Read incident edges or scan by kind. Empty kind lists select all kinds.
            pub trait EdgeReads {
                fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError>;
                fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError>;
                fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError>;
                fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError>;
                /// The edges of any of `kinds` (every kind when empty), in row (`edges.id`) order; `Store` answers as
                /// `Store::edges_of_kind`. `Store` and `LayeredStore` both implement it.
                fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError>;
            }

            /// Remove edges by key and read the highest visible edge id.
            pub trait EdgeWrites {
                fn delete_edges_by_key(&self, keys: &[EdgeKey]) -> Result<usize, GraphError>;

                /// The highest edge id: the rebind's watermark. On a stack it is a layered id, in the id space the
                /// resolution-edge reads hand out. It is a read, kept here rather than in `EdgeReads`, so `IndexRead` does not
                /// change.
                fn max_edge_id(&self) -> Result<i64, GraphError>;
            }
        }
    };
}
