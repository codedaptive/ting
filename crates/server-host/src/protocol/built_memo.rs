use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Sender;

#[derive(Default)]
pub(super) struct BuiltMemo {
    pub(super) own_layers: RefCell<HashMap<PathBuf, Option<bool>>>,
    pub(super) indexes: RefCell<HashMap<PathBuf, bool>>,
    pub(super) start: RefCell<Option<(PathBuf, Sender<bool>)>>,
}
