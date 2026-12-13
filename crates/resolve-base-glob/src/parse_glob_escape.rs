use super::legacy_glob_octal;
use super::regex_glob_class;
use super::CargoGlobError;
use super::GlobNode;

pub(super) fn parse_glob_escape(
    input: &[u16],
    index: &mut usize,
) -> Result<GlobNode, CargoGlobError> {
    let Some(unit) = input.get(*index).copied() else {
        return Ok(GlobNode::Literal(vec![92]));
    };
    *index += 1;
    if let Some(node) = regex_glob_class(unit) {
        return Ok(node);
    }
    let node = match unit {
        98 => GlobNode::Boundary(true),
        66 => GlobNode::Boundary(false),
        49..=57 => {
            let begin = *index - 1;
            while input.get(*index).is_some_and(|u| matches!(u, 48..=57)) {
                *index += 1;
            }
            GlobNode::DecimalEscape(input[begin..*index].to_vec())
        }
        48 => {
            let mut text = vec![48];
            while text.len() < 3 && input.get(*index).is_some_and(|u| matches!(u, 48..=55)) {
                text.push(input[*index]);
                *index += 1;
            }
            GlobNode::Literal(legacy_glob_octal(&text))
        }
        107 => {
            if input.get(*index) == Some(&60) {
                if let Some(end) = input[*index + 1..].iter().position(|u| *u == 62) {
                    let name = decode_name(&input[*index + 1..*index + 1 + end]);
                    *index += end + 2;
                    return Ok(GlobNode::NamedBackref(name));
                }
            }
            GlobNode::NamedBackref(Vec::new())
        }
        120 | 117 => {
            let count = if unit == 120 { 2 } else { 4 };
            let value = input.get(*index..*index + count).and_then(|text| {
                text.iter().try_fold(0u16, |value, unit| {
                    char::from_u32(u32::from(*unit))
                        .and_then(|c| c.to_digit(16))
                        .and_then(|digit| u16::try_from(digit).ok())
                        .map(|digit| value * 16 + digit)
                })
            });
            match value {
                Some(value) => {
                    *index += count;
                    GlobNode::Literal(vec![value])
                }
                None => GlobNode::Literal(vec![unit]),
            }
        }
        99 => match input.get(*index) {
            Some(next @ (65..=90 | 97..=122)) => {
                *index += 1;
                GlobNode::Literal(vec![*next % 32])
            }
            _ => GlobNode::Literal(vec![92, 99]),
        },
        110 => GlobNode::Literal(vec![10]),
        114 => GlobNode::Literal(vec![13]),
        116 => GlobNode::Literal(vec![9]),
        118 => GlobNode::Literal(vec![11]),
        102 => GlobNode::Literal(vec![12]),
        unit => GlobNode::Literal(vec![unit]),
    };
    Ok(node)
}

fn decode_name(input: &[u16]) -> Vec<u16> {
    let mut out = Vec::new();
    let mut index = 0;
    while index < input.len() {
        if let Some((next, value)) = name_escape(input, index) {
            out.extend(value.encode_utf16(&mut [0; 2]).iter().copied());
            index = next;
        } else {
            out.push(input[index]);
            index += 1;
        }
    }
    out
}

fn name_escape(input: &[u16], index: usize) -> Option<(usize, char)> {
    if input.get(index..index + 2) != Some(&[92, 117]) {
        return None;
    }
    let (begin, end, next) = if input.get(index + 2) == Some(&123) {
        let begin = index + 3;
        let end = begin + input.get(begin..)?.iter().position(|unit| *unit == 125)?;
        (begin, end, end + 1)
    } else {
        (index + 2, index + 6, index + 6)
    };
    let units = input.get(begin..end)?;
    if units.is_empty() {
        return None;
    }
    let value = units.iter().try_fold(0u32, |value, unit| {
        value
            .checked_mul(16)?
            .checked_add(char::from_u32(u32::from(*unit))?.to_digit(16)?)
    })?;
    Some((next, char::from_u32(value)?))
}
