use std::path::Path;
use std::sync::Arc;

use persistence_kit::{ColumnDeclaration, ColumnType, RowStore, SchemaDeclaration, TableDeclaration};
use queuekit::{PersistenceKitBackend, QueueKit};

use super::connect_queue_file::connect_queue_file;
use super::{BuilderQueueError, JOB_ASKED, JOB_STARTS};

pub(super) fn open_kit(
    path: &Path,
) -> Result<(QueueKit<PersistenceKitBackend>, Arc<dyn RowStore>), BuilderQueueError> {
    let storage = connect_queue_file(path)?;
    PersistenceKitBackend::open_schema(storage.as_ref())
        .map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
    let starts = TableDeclaration::new(
        JOB_STARTS,
        vec![
            ColumnDeclaration::new("id", ColumnType::Text),
            ColumnDeclaration::new("root", ColumnType::Text),
            ColumnDeclaration::new("started_ms", ColumnType::Int),
        ],
        vec!["id".into()],
    );
    storage
        .open(&SchemaDeclaration::new("TesseraBuilderJobStarts", 1, vec![starts]))
        .map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
    let asked = TableDeclaration::new(
        JOB_ASKED,
        vec![ColumnDeclaration::new("id", ColumnType::Text)],
        vec!["id".into()],
    );
    storage
        .open(&SchemaDeclaration::new("TesseraBuilderJobAsked", 1, vec![asked]))
        .map_err(|err| BuilderQueueError::Kit(err.to_string()))?;
    let kit = QueueKit::new(PersistenceKitBackend::new(storage.clone()));
    Ok((kit, storage.row_store()))
}
