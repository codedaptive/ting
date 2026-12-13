//! `NotIndexedCounts + NotIndexedCounts`.

use std::ops::Add;

use crate::NotIndexedCounts;

impl Add for NotIndexedCounts {
    type Output = NotIndexedCounts;

    /// Each class summed on its own.
    fn add(self, other: NotIndexedCounts) -> NotIndexedCounts {
        NotIndexedCounts { code: self.code + other.code, data: self.data + other.data }
    }
}
