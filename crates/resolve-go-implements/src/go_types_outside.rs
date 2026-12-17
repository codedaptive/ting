//! `GoTypes::outside`: what each Go type embeds from outside the index (fork 4fdda779,
//! callback-synthesizer.ts:1221-1239).

use std::collections::HashMap;

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, ReferenceKind};

use resolve_go_standard::go_stdlib_method_key;
use resolve_go_standard::go_stdlib_methods;
use crate::go_types::GoTypes;
use resolve_go_qualifiers::go_ref_qualification;
use resolve_go_memo::GoMemo;
use resolve_synthesis_graph::SynthesisGraph;

/// The outside types one Go type embeds: per standard-library type (or `error`), its methods by
/// `go_stdlib_method_key` → `params/results`; and every other one as a name the same embedding elsewhere shares.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct GoOutside {
    pub stdlib: Vec<HashMap<String, String>>,
    pub opaque: Vec<String>,
}

impl GoTypes<'_> {
    /// The failed `extends` rows held by `ids`, each a Go row with a file path, by the node holding it. The package a
    /// row is written through (`go_ref_qualification`) picks the table entry: the imported package's type, or with
    /// no qualifier the predeclared `error`. A type the table does not know is named `<import path>.<name>` when
    /// imported, `<qualifier>.<name>` when written through a qualifier no import binds, else `<dir of file>#<name>`.
    pub fn outside(
        graph: &dyn SynthesisGraph,
        ctx: &dyn ResolutionContext,
        ids: &[&str],
    ) -> HashMap<String, GoOutside> {
        let memo = GoMemo::default();
        let mut outside: HashMap<String, GoOutside> = HashMap::new();
        for row in graph.failed_references_from_nodes(ids, &[ReferenceKind::Edge(EdgeKind::Extends)]) {
            let Some(file_path) = row.file_path.as_deref().filter(|path| !path.is_empty()) else {
                continue;
            };
            if row.language != Some(Language::Go) {
                continue;
            }
            let name = &row.reference_name;
            let qualification = go_ref_qualification(&UnresolvedRef::from_reference(&row, ctx), ctx, &memo);
            let import_path = qualification.imported.as_ref().map(|i| i.source.as_str());
            let known = match (&qualification.imported, &qualification.written) {
                (Some(_), _) => go_stdlib_methods(import_path, name),
                (None, Some(_)) => None,
                (None, None) => go_stdlib_methods(None, name),
            };
            let found = outside.entry(row.from_node_id.clone()).or_default();
            if let Some(methods) = known {
                let keyed = methods.iter().map(|(m, arity)| (go_stdlib_method_key(import_path, m), arity.to_string()));
                found.stdlib.push(keyed.collect());
            } else if let Some(source) = import_path {
                found.opaque.push(format!("{source}.{name}"));
            } else if let Some(written) = &qualification.written {
                found.opaque.push(format!("{written}.{name}"));
            } else {
                let file = file_path.replace('\\', "/");
                let dir = file.rfind('/').map_or("", |i| &file[..i]);
                found.opaque.push(format!("{dir}#{name}"));
            }
        }
        outside
    }
}
