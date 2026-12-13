use std::any::TypeId;

#[test]
fn graph_payloads_have_one_identity() {
    macro_rules! shared {
        ($($name:ident),+ $(,)?) => {
            $(assert_eq!(TypeId::of::<graph_api::$name>(), TypeId::of::<graph_data::$name>(), stringify!($name));)+
        };
    }
    shared!(
        BatchReport,
        CatalogNode,
        DominantFileResult,
        EdgeKey,
        GraphCounts,
        GraphError,
        IndexCompletion,
        LayerId,
        LayerState,
        NameSubstringMatch,
        NameSubstringOptions,
        ReferenceKey,
        ReplaceReport,
        SearchTotals,
        StoreBatch,
        SynthesisReplaceReport,
    );
}
