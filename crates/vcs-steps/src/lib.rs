//! Repository events supplied by test fixtures between client calls.
use std::path::Path;

/// Paths name files relative to the checkout unless they identify another checkout or store.
#[derive(Clone)]
pub enum Step<'a, E> {
    Write(&'a str, &'a str),
    WriteRaw(&'a [u8], &'a str),
    Remove(&'a str),
    Ignore(&'a str),
    LeaveOut(&'a str),
    Link(&'a Path),
    BrokenMarker,
    MissingCommon,
    RedirectCommon(&'a Path),
    RemoveCheckout,
    Bare,
    Tag(&'a str),
    Orphan,
    Fail(&'static str, E),
}
