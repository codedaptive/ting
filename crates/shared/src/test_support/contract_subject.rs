use std::{any::Any, path::PathBuf};

use crate::FileSource;

pub struct ContractSubject {
    pub source: Box<dyn FileSource>,
    pub root: PathBuf,
    pub modified_at: Option<i64>,
    pub has_identity: bool,
    pub keep: Box<dyn Any>,
}
