//! `blank_units`: spaces over a span of a JavaScript string, some units kept.

/// Every unit of `units[from..to]` (clamped to the string) becomes a space, except those in `keep`: the fork's
/// `text.replace(/[^\r\n]/g, ' ')` is `keep = b"\r\n"`, `/[^\r]/g` is `b"\r"`, `/[^\n]/g` is `b"\n"`.
pub fn blank_units(units: &mut [u16], from: usize, to: usize, keep: &[u8]) {
    let to = to.min(units.len());
    for unit in units.iter_mut().take(to).skip(from) {
        if !(*unit < 0x80 && keep.contains(&(*unit as u8))) {
            *unit = u16::from(b' ');
        }
    }
}
