use std::cell::Cell;

thread_local! {
    static OPEN_OWNER: Cell<Option<usize>> = const { Cell::new(None) };
}

#[must_use]
pub(crate) struct StoreBracketMark {
    earlier: Option<usize>,
}

impl StoreBracketMark {
    pub(crate) fn set<T>(owner: &T) -> StoreBracketMark {
        StoreBracketMark { earlier: OPEN_OWNER.replace(Some(address_of(owner))) }
    }

    pub(crate) fn is_open<T>(owner: &T) -> bool {
        OPEN_OWNER.get() == Some(address_of(owner))
    }
}

impl Drop for StoreBracketMark {
    fn drop(&mut self) {
        OPEN_OWNER.set(self.earlier);
    }
}

fn address_of<T>(owner: &T) -> usize {
    std::ptr::from_ref(owner) as usize
}
