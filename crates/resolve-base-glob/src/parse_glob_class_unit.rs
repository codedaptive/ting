use super::parse_glob_escape;
use super::CargoGlobError;
use super::GlobNode;

/// Decode one regex class atom, including Annex B octal/control escapes and shorthand complements.
pub(super) fn parse_glob_class_unit(
    input: &[u16],
    cursor: &mut usize,
) -> Result<Vec<(u16, u16)>, CargoGlobError> {
    let unit = input[*cursor];
    *cursor += 1;
    if unit != 92 {
        return Ok(vec![(unit, unit)]);
    }
    if matches!(input.get(*cursor), Some(48..=57)) {
        let begin = *cursor;
        let limit = if input[begin] <= 51 { 3 } else { 2 };
        while *cursor < begin + limit && input.get(*cursor).is_some_and(|u| matches!(u, 48..=55)) {
            *cursor += 1;
        }
        if begin == *cursor {
            *cursor += 1;
        }
        return Ok(legacy_glob_octal(&input[begin..*cursor])
            .into_iter()
            .map(|u| (u, u))
            .collect());
    }
    if input.get(*cursor) == Some(&98) {
        *cursor += 1;
        return Ok(vec![(8, 8)]);
    }
    if input.get(*cursor) == Some(&99)
        && input
            .get(*cursor + 1)
            .is_some_and(|u| matches!(u, 48..=57 | 95))
    {
        let unit = input[*cursor + 1] % 32;
        *cursor += 2;
        return Ok(vec![(unit, unit)]);
    }
    match parse_glob_escape(input, cursor)? {
        GlobNode::Class { ranges, negated } => {
            Ok(if negated { complement(ranges) } else { ranges })
        }
        GlobNode::Literal(text) => Ok(text.into_iter().map(|u| (u, u)).collect()),
        GlobNode::NamedBackref(_) => Ok(vec![(107, 107)]),
        _ => Ok(Vec::new()),
    }
}

fn complement(mut ranges: Vec<(u16, u16)>) -> Vec<(u16, u16)> {
    ranges.sort();
    let mut out = Vec::new();
    let mut next = 0u32;
    for (a, b) in ranges {
        if next < u32::from(a) {
            if let Ok(start) = u16::try_from(next) {
                out.push((start, a - 1));
            }
        }
        next = u32::from(b) + 1;
    }
    if let Ok(start) = u16::try_from(next) {
        out.push((start, u16::MAX));
    }
    out
}

pub(super) fn posix_ranges(name: &[u16]) -> Option<Vec<(u16, u16)>> {
    Some(match String::from_utf16_lossy(name).as_str() {
        "alnum" => vec![(97, 122), (65, 90), (48, 57)],
        "alpha" => vec![(97, 122), (65, 90)],
        "ascii" => vec![(0, 127)],
        "blank" => vec![(32, 32), (9, 9)],
        "cntrl" => vec![(0, 31), (127, 127)],
        "digit" => vec![(48, 57)],
        "graph" => vec![(33, 126)],
        "lower" => vec![(97, 122)],
        "print" => vec![(32, 126)],
        "punct" => vec![(33, 47), (58, 64), (91, 96), (123, 126)],
        "space" => vec![(9, 13), (32, 32)],
        "upper" => vec![(65, 90)],
        "word" => vec![(65, 90), (97, 122), (48, 57), (95, 95)],
        "xdigit" => vec![(65, 70), (97, 102), (48, 57)],
        _ => return None,
    })
}

/// ECMAScript non-unicode shorthands operate on UTF-16 units; \w is ASCII and \s includes FEFF, not U+0085.
pub(super) fn regex_glob_class(unit: u16) -> Option<GlobNode> {
    let ranges = match unit {
        100 | 68 => vec![(48, 57)],
        119 | 87 => vec![(48, 57), (65, 90), (95, 95), (97, 122)],
        115 | 83 => vec![
            (9, 13),
            (32, 32),
            (160, 160),
            (5760, 5760),
            (8192, 8202),
            (8232, 8233),
            (8239, 8239),
            (8287, 8287),
            (12288, 12288),
            (65279, 65279),
        ],
        _ => return None,
    };
    Some(GlobNode::Class {
        ranges,
        negated: matches!(unit, 68 | 87 | 83),
    })
}

/// Annex B non-unicode DecimalEscape fallback: at most three octal digits, and only values through 255.
pub(super) fn legacy_glob_octal(digits: &[u16]) -> Vec<u16> {
    let limit = if digits.first().is_some_and(|u| *u <= 51) {
        3
    } else {
        2
    };
    let length = digits
        .iter()
        .take(limit)
        .take_while(|u| matches!(u, 48..=55))
        .count();
    if length == 0 {
        return digits.to_vec();
    }
    let mut text = vec![digits[..length]
        .iter()
        .fold(0, |value, unit| value * 8 + unit - 48)];
    text.extend_from_slice(&digits[length..]);
    text
}
