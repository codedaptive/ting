use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::mpsc::Sender;

#[derive(Default)]
pub(super) struct BuiltMemo {
    pub(super) own_layers: RefCell<HashMap<PathBuf, Result<Option<bool>, ErrorKind>>>,
    pub(super) layer_busy: Cell<bool>,
    pub(super) indexes: RefCell<HashMap<PathBuf, bool>>,
    pub(super) start: RefCell<Option<(PathBuf, Sender<bool>)>>,
}
