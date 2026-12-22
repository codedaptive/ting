use std::collections::HashMap;

use crate::database::keys::ReferenceKey;

pub(super) type ReferenceCopies = (Vec<(ReferenceKey, Vec<(i64, i64)>)>, HashMap<ReferenceKey, Vec<Option<i64>>>);
