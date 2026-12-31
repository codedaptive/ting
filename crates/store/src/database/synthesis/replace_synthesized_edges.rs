use std::collections::BTreeMap;

use persistence_kit::{RowStore, StoragePredicate, TypedValue};
use ::shared::Edge;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use super::replace_synthesized_rows::replace_synthesized_rows;
use super::SynthesisReplaceReport;
use crate::database::layered::SynthesisWrites;
use crate::database::overlay::insert_or_ignore::insert_or_ignore;
use crate::database::query::text_in_chunks::text_in_chunks;

impl Store {
    pub fn replace_synthesized_edges(
        &self,
        edges: &[Edge],
        input_files: &[&str],
    ) -> Result<SynthesisReplaceReport, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return SynthesisWrites::replace_synthesized_edges(layer, edges, input_files);
        }
        self.write_transaction(|rows| replace_synthesized_rows(rows, None, edges, input_files))
    }

    pub(in crate::database) fn replace_synthesis_inputs(
        rows: &dyn RowStore,
        scope: Option<&[&str]>,
        recorded: impl IntoIterator<Item = TypedValue>,
    ) -> Result<(), StoreError> {
        let predicates = match scope {
            Some(paths) => text_in_chunks("synthesis_inputs", "file_path", paths),
            None => vec![StoragePredicate::IsTrue],
        };
        for predicate in predicates {
            rows.delete("synthesis_inputs", &predicate).map_err(StoreError::Kit)?;
        }
        for path in recorded {
            let values = BTreeMap::from([("file_path".to_string(), path)]);
            insert_or_ignore(rows, "synthesis_inputs", values)?;
        }
        Ok(())
    }
}
