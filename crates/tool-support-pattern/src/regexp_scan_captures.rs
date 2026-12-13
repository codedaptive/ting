/// Port of V8 `ScanForCaptures` for grep-core.ts's non-Unicode pattern check.
/// Possible named captures count even when their names will fail later parsing.
pub(super) fn regexp_scan_captures(input: &[u16]) -> (usize, bool) {
    let mut captures = 0;
    let mut named = false;
    let mut in_class = false;
    let mut i = 0;
    while i < input.len() {
        match input[i] {
            0x5c => {
                i += 2;
                continue;
            }
            0x5d => in_class = false,
            0x5b => in_class = true,
            0x28 if !in_class => {
                if input.get(i + 1) != Some(&0x3f) {
                    captures += 1;
                } else if input.get(i + 2) == Some(&0x3c) && !matches!(input.get(i + 3), Some(0x3d | 0x21)) {
                    named = true;
                    captures += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    (captures, named)
}
