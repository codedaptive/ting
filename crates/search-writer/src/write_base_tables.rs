//! `write_base_tables`: replace the sidecar's tables with a rebuild's.

use persistence_kit::{Storage, StoragePredicate};

use super::build_base::PROGRESS_PULSE_EVERY;
use super::run_in_transaction::run_in_transaction;
use super::run_in_transaction::TransactionFailure;
use search_sidecar::doc_row;
use search_sidecar::write_search_meta;
use search_sidecar::DocTier;
use search_sidecar::SearchMeta;

/// In one transaction on `storage` (`run_in_transaction`): every `search_docs` row becomes one `DocTier::Base` row
/// per `(node id, file path, tokens)` of `docs`, and `search_meta` points at base `generation` with the new live
/// corpus totals, a bumped delta generation and no stamp or stamp basis (the caller empties the delta tier next).
/// Returns the meta written.
/// `progress` is called after every `PROGRESS_PULSE_EVERY` rows inserted.
/// An error in the writes rolls the transaction back; a failed commit may leave the connection's transaction state
/// unknown, so on any error the caller closes `storage`'s connection.
pub(super) fn write_base_tables(
    storage: &dyn Storage,
    docs: &[(&str, &str, Vec<String>)],
    generation: i64,
    old: SearchMeta,
    progress: &mut dyn FnMut(),
) -> Result<SearchMeta, String> {
    let failed = |err: &dyn std::fmt::Display| format!("search sidecar: rebuild: {err}");
    let mut written = SearchMeta::default();
    let outcome = run_in_transaction(storage, &mut |rows| {
        rows.delete("search_docs", &StoragePredicate::IsTrue)
            .map_err(|err| failed(&err))?;
        let mut total_tokens = 0;
        for (index, (id, file, tokens)) in docs.iter().enumerate() {
            let length = tokens.len() as i64;
            rows.insert("search_docs", doc_row(id, file, length, DocTier::Base))
                .map_err(|err| failed(&err))?;
            total_tokens += length;
            if (index + 1) % PROGRESS_PULSE_EVERY == 0 {
                progress();
            }
        }
        written = SearchMeta {
            documents: docs.len() as i64,
            total_tokens,
            base_generation: generation,
            delta_generation: old.delta_generation + 1,
            store_revision: None,
            content_basis: false,
        };
        write_search_meta(rows, &written)
    });
    match outcome {
        Ok(()) => Ok(written),
        Err(TransactionFailure::Block(err)) => Err(err),
        Err(TransactionFailure::Begin(err) | TransactionFailure::Commit(err)) => Err(failed(&err)),
    }
}
