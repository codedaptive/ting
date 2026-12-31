use std::sync::Arc;

use ::store::Store;

pub(super) type GraphSearchFillHook = Arc<dyn Fn(&Store) -> Result<(), String> + Send + Sync>;
