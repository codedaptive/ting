//! `TypeParameterMemo`: the type parameters read from each declaration, kept for one resolver.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use super::declared_parameters::DeclaredParameters;

/// Memo of the parameters each declaration declares, by node id (the fork's `WeakMap` per context). A resolver owns
/// one; `clear` drops it (the fork's `clearTypeParameterMemos`).
#[derive(Default)]
pub struct TypeParameterMemo {
    pub declared: Mutex<HashMap<String, Arc<DeclaredParameters>>>,
}
