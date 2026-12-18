use std::path::Path;

use ::store::location::{classify_db_file, DbFileKind};
use ::store::schema::STORE_SCHEMA_VERSION;

pub(crate) fn is_old_format(db: &Path) -> bool {
    matches!(classify_db_file(db), Ok(DbFileKind::StoreVersion(found)) if 0 < found && found < STORE_SCHEMA_VERSION)
}
