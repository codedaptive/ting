//! Grammar shapes used by the common candidate normalizer, not language-specific walkers.

pub struct FnRefSpec {
    pub ids: &'static [&'static str],
    pub layers: &'static [(&'static str, Option<&'static str>)],
    pub unwrap: &'static [(&'static str, Option<&'static str>)],
    pub special: &'static [&'static str],
    pub address_only: bool,
    pub ungated_initializers: bool,
}
