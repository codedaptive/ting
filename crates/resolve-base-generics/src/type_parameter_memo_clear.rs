//! `TypeParameterMemo::clear`.

use super::type_parameter_memo::TypeParameterMemo;

impl TypeParameterMemo {
    /// Forget every declaration read so far (the graph changed).
    pub fn clear(&self) {
        if let Ok(mut declared) = self.declared.lock() {
            declared.clear();
        }
    }
}
