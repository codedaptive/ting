//! Implement graph-api for each SQLite handle using its existing methods.
#[doc(hidden)]
#[macro_export]
macro_rules! graph_call {
    (layer_id, $call:path, $s:ident) => { $call($s).path().to_owned() };
    (layer_stamps, $call:path, $s:ident) => {
        $call($s).map_err($crate::bridge::graph_error).map(|stamps| {
            stamps.into_iter().map(|(revision, state, copied)| {
                let LayerState { layer, recorded_revision, writes, completion } = state;
                let layer = layer.path().to_owned();
                (revision, LayerState { layer, recorded_revision, writes, completion }, copied)
            }).collect()
        })
    };
    ($name:ident, $call:path, $s:ident $(, $arg:ident)*) => {
        $call($s $(, $arg)*).map_err($crate::bridge::graph_error)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! forward_graph {
    ($( $(#[$doc:meta])* pub trait $bound:ident {
        $( $(#[$method:meta])* fn $name:ident(&$s:ident $(, $arg:ident : $ty:ty)* $(,)?)
            -> $out:ty $($body:block)? $(;)? )*
    })*) => {
        $(impl graph_api::$bound for Handle {
            $(fn $name(&$s $(, $arg: $ty)*) -> $out {
                $crate::graph_call!($name, $crate::native::$bound::$name, $s $(, $arg)*)
            })*
        })*
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! implement_graph {
    ($handle:ty) => {
        mod graph_implementation {
            use graph_api::*;
            use shared::{Edge, EdgeKind, FileRecord, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};
            use std::collections::{BTreeMap, BTreeSet};
            use $crate::{forward_graph, forward_rows};
            type Handle = $handle;
            graph_api::graph_files!(forward_graph);
            graph_api::graph_graph!(forward_graph);
            graph_api::graph_index!(forward_graph);
            graph_api::graph_layers!(forward_graph);
            graph_api::graph_row_ids!(forward_rows);
            graph_api::graph_sync!(forward_graph);
            graph_api::graph_top_level_signature_nodes!(forward_graph);
            impl graph_api::OverlayBase for Handle {}
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! forward_rows {
    ($(#[$doc:meta])* pub trait $bound:ident {
        $( $(#[$method:meta])* fn $name:ident(&$s:ident, $arg:ident : $ty:ty) -> $out:ty; )*
    }) => {
        impl graph_api::$bound for Handle {
            $(fn $name(&$s, $arg: $ty) -> $out {
                graph_api::backend::$bound::$name($s, $arg).map_err($crate::bridge::graph_error)
            })*
        }
    };
}
