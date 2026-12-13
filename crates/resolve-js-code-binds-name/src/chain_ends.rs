//! `chain_ends`: where a repeated piece of a parameter pattern can stop (4fdda779 name-matcher.ts:14064-14066, the
//! `PARAM_PART+`, `PARAM_PART*` and modifier repetitions).

/// Every end of `step` repeated at least `min` times from `p`, in order. Each step has one end, so the repetitions
/// form one chain; the pattern after it may follow any of them. A step that does not advance ends the chain.
pub(crate) fn chain_ends(
    text: &str,
    p: usize,
    min: usize,
    step: impl Fn(&str, usize) -> Option<usize>,
) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut k = p;
    let mut count = 0;
    loop {
        if count >= min {
            ends.push(k);
        }
        match step(text, k) {
            Some(next) if next > k => k = next,
            _ => return ends,
        }
        count += 1;
    }
}
