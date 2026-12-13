//! `PATTERN_REACH`: how far a bracket walk reads (4fdda779 callback-synthesizer.ts:2365-2366).

/// No pattern or parameter list runs longer, so `enclosing_opener` and `matching_closer` stop this many bytes out.
pub(crate) const PATTERN_REACH: isize = 10_000;
