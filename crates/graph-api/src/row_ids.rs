/// Read the depth of this layer in its stack.
pub trait LayerDepth {
    /// 0 for a full index; one more than its base for an overlay. A `LayeredStore` tags the row ids of its own
    /// rows with its depth, so ids from different layers of one stack never collide.
    fn layer_depth(&self) -> u32;
}

// Keep one declaration for graph clients and handles that retain a native error.
#[doc(hidden)]
#[macro_export]
macro_rules! graph_row_ids {
    ($emit:ident) => {
        $emit! {
            /// Look up visible rows using ids from the merged graph.
            pub trait LayeredRowIds {
                /// Every edge of any kind out of any of `sources`, each with its layered row id.
                fn edges_out_of_with_ids(&self, sources: &[&str]) -> Result<Vec<(i64, Edge)>, GraphError>;

                /// Every edge of any kind into any of `targets`, each with its layered row id.
                fn edges_into_with_ids(&self, targets: &[&str]) -> Result<Vec<(i64, Edge)>, GraphError>;

                /// The edge with layered row id `id`, or `None` when the layer shows no edge with that id.
                fn edge_by_row_id(&self, id: i64) -> Result<Option<Edge>, GraphError>;

                /// The reference with layered row id `id`, its `row_id` set to `id`, or `None` when the layer shows no reference
                /// with that id.
                fn reference_by_row_id(&self, id: i64) -> Result<Option<UnresolvedReference>, GraphError>;

                /// `(layered node row id, node id)` for each node of `ids` the layer shows, in no particular order: the `row_id`
                /// its merged node catalog (`node_catalog_after`) gives that node.
                fn node_row_ids(&self, ids: &[&str]) -> Result<Vec<(i64, String)>, GraphError>;
            }
        }
    };
}
