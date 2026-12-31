use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap};

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::overlay::retryable_candidate::RetryableCandidate;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use crate::database::query::text_eq::text_eq;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::database::writes::receiver_name::receiver_name;
use crate::row::{unresolved_reference_from_row, RowError, SqlValue};

#[derive(Clone, Copy)]
enum Matched<'a> {
    Column(&'static str),
    Name(&'a str),
}

impl Store {
    pub(in crate::database) fn failed_retryable_candidates(
        &self,
        names: &[&str],
    ) -> Result<Vec<RetryableCandidate>, StoreError> {
        if names.is_empty() {
            return Ok(Vec::new());
        }
        let rows = self.rows();
        let rows = rows.as_ref();
        let cols = &[
            "id",
            "from_node_id",
            "reference_name",
            "reference_kind",
            "line",
            "col",
            "name_tail",
            "member_tail",
            "module_parked",
        ];
        let failed = text_eq("unresolved_refs", "status", "failed");
        let module = StoragePredicate::And(vec![
            failed.clone(),
            StoragePredicate::Eq(
                Column::new("unresolved_refs", "module_parked"),
                TypedValue::Int(1),
            ),
        ]);
        let mut out: Vec<RetryableCandidate> = Vec::new();
        let mut positions: HashMap<i64, usize> = HashMap::new();
        let mut run_query = |predicate: &StoragePredicate, matched: Matched<'_>| -> Result<(), StoreError> {
            for row in projected(rows, "unresolved_refs", cols, predicate)? {
                let name = match matched {
                    Matched::Column(column) => text_column(&row, column)?,
                    Matched::Name(name) => name,
                }
                .to_owned();
                let reference = unresolved_reference_from_row(&row).map_err(StoreError::Row)?;
                let row_id = reference.row_id.ok_or(StoreError::Row(RowError::WrongType {
                    column: "id",
                    expected: "integer",
                    found: SqlValue::Null,
                }))?;
                match positions.entry(row_id) {
                    Entry::Occupied(at) => {
                        out[*at.get()].matched.insert(name);
                    }
                    Entry::Vacant(slot) => {
                        slot.insert(out.len());
                        out.push(RetryableCandidate {
                            row_id,
                            key: ReferenceKey::from(&reference),
                            name_tail: text_column(&row, "name_tail")?.to_owned(),
                            member_tail: text_column(&row, "member_tail")?.to_owned(),
                            module_parked: matches!(row.get("module_parked"), Some(SqlValue::Integer(1))),
                            matched: BTreeSet::from([name]),
                        });
                    }
                }
            }
            Ok(())
        };
        for (column, scope) in [
            ("name_tail", &failed),
            ("reference_name", &module),
            ("member_tail", &module),
        ] {
            for chunk in text_in_chunks("unresolved_refs", column, names) {
                let predicate = StoragePredicate::And(vec![scope.clone(), chunk]);
                run_query(&predicate, Matched::Column(column))?;
            }
        }
        let unique: BTreeSet<&str> = names.iter().copied().collect();
        let reference_name = Column::new("unresolved_refs", "reference_name");
        for name in unique {
            if !receiver_name(name) {
                continue;
            }
            let predicate = StoragePredicate::And(vec![
                module.clone(),
                StoragePredicate::Gte(reference_name.clone(), TypedValue::Text(format!("{name}."))),
                StoragePredicate::Lt(reference_name.clone(), TypedValue::Text(format!("{name}/"))),
            ]);
            run_query(&predicate, Matched::Name(name))?;
        }
        Ok(out)
    }
}
