use std::cell::Cell;

use super::HeldVerdict;

pub(super) fn count_held<'a>(
    verdict: impl Fn(&str) -> HeldVerdict + 'a,
    sparse_unread: &'a Cell<bool>,
) -> impl Fn(&str) -> bool + 'a {
    move |path| match verdict(path) {
        HeldVerdict::Held => true,
        HeldVerdict::NotHeld => false,
        HeldVerdict::Unknown => {
            sparse_unread.set(true);
            false
        }
    }
}
