use super::{Unread, NOT_INDEXED, NOT_READ};

impl Unread {
    pub fn reason(&self) -> &'static str {
        match self {
            Self::LeftOut => NOT_INDEXED,
            Self::Unknown => NOT_READ,
        }
    }
}
