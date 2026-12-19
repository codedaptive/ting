use regex::{Captures, Match};

pub(crate) fn import_group<'a>(captures: &Captures<'a>) -> Option<Match<'a>> {
    captures.get(1).or_else(|| captures.get(2))
}
