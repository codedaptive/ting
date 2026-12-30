use std::collections::{BTreeMap, BTreeSet, HashMap};

use persistence_kit::{RowStore, TypedValue};

use ::shared::UnresolvedReference;

use super::hide_base_reference::hide_base_reference;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::writes::reference_values::reference_values;
use crate::layer_file::OverrideCause;

pub(in crate::database) fn copy_base_rows(
    rows: &dyn RowStore,
    references: &[UnresolvedReference],
    extra: impl Fn(&UnresolvedReference) -> Option<BTreeMap<String, TypedValue>>,
    causes: impl Fn(&ReferenceKey) -> BTreeSet<OverrideCause>,
) -> Result<usize, StoreError> {
    let mut ordinals: HashMap<ReferenceKey, i64> = HashMap::new();
    for reference in references {
        let key = ReferenceKey::from(reference);
        let ordinal = ordinals.entry(key.clone()).or_insert(0);
        let mut values = reference_values(reference)?;
        if let Some(fields) = extra(reference) {
            values.extend(fields);
        }
        values.insert("copy_ordinal".to_string(), TypedValue::Int(*ordinal));
        rows.insert("unresolved_refs", values).map_err(StoreError::Kit)?;
        if *ordinal == 0 {
            hide_base_reference(rows, &key, &causes(&key))?;
        }
        *ordinal += 1;
    }
    Ok(references.len())
}
