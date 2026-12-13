//! JavaScript own-property enumeration: canonical array indices, then first-insertion order.

use std::collections::HashMap;

/// Keep the last value for each key and list integer keys first.
pub fn ordered_properties(properties: &[(Vec<u16>, usize)]) -> Vec<(&[u16], usize)> {
    let mut positions: HashMap<&[u16], usize> = HashMap::new();
    let mut entries: Vec<(&[u16], usize)> = Vec::new();
    for (key, value) in properties {
        match positions.get(key.as_slice()) {
            Some(&position) => entries[position] = (key, *value),
            None => {
                positions.insert(key.as_slice(), entries.len());
                entries.push((key, *value));
            }
        }
    }
    // Stable sorting leaves ordinary properties at their first insertion positions; duplicates only replace values.
    entries.sort_by_key(|(key, _)| array_index(key).map_or((1, 0), |index| (0, index)));
    entries
}

fn array_index(key: &[u16]) -> Option<u32> {
    if key.is_empty() || (key.len() > 1 && key[0] == u16::from(b'0')) {
        return None;
    }
    let index = key.iter().try_fold(0u32, |value, &unit| {
        value.checked_mul(10)?.checked_add(u32::from(
            unit.checked_sub(u16::from(b'0')).filter(|&digit| digit < 10)?,
        ))
    })?;
    // 2^32-1 is not an array index, even though its spelling is canonical.
    (index < u32::MAX).then_some(index)
}
