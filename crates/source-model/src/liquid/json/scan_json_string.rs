//! `scan_json_string`: one JSON string, as the npm `jsonc-parser` scanner's `scanString` and `JSON.parse` both
//! read it.

/// The string whose opening `"` is at `open` in `units`: its decoded UTF-16 units and the offset just past its
/// closing quote. The escapes are `\" \\ \/ \b \f \n \r \t` and `\u` with exactly four hex digits (any unit, a lone
/// surrogate included). None for what both readers reject: an unterminated string, any other escape, and a raw unit
/// below U+0020 (a line break or another control character).
pub(crate) fn scan_json_string(units: &[u16], open: usize) -> Option<(Vec<u16>, usize)> {
    let mut out = Vec::new();
    let mut i = open + 1;
    loop {
        let unit = *units.get(i)?;
        i += 1;
        match unit {
            0x22 => return Some((out, i)),
            0x5C => {
                let escaped = *units.get(i)?;
                i += 1;
                out.push(match escaped {
                    0x22 | 0x5C | 0x2F => escaped,
                    0x62 => 0x08,
                    0x66 => 0x0C,
                    0x6E => 0x0A,
                    0x72 => 0x0D,
                    0x74 => 0x09,
                    0x75 => {
                        let hex = units.get(i..i + 4)?;
                        i += 4;
                        hex.iter().try_fold(0u16, |acc, &h| Some(acc * 16 + hex_digit(h)?))?
                    }
                    _ => return None,
                });
            }
            0x00..=0x1F => return None,
            _ => out.push(unit),
        }
    }
}

/// The value of the hex digit `unit`, or None.
fn hex_digit(unit: u16) -> Option<u16> {
    match unit {
        0x30..=0x39 => Some(unit - 0x30),
        0x41..=0x46 => Some(unit - 0x41 + 10),
        0x61..=0x66 => Some(unit - 0x61 + 10),
        _ => None,
    }
}
