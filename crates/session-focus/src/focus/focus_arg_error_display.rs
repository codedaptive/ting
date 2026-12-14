//! `FocusArgError` displays as its message alone.

use super::FocusArgError;
use std::fmt;

impl fmt::Display for FocusArgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
