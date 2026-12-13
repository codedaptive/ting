//! `jj_sparse_prefixes`: the sparse prefixes a jj working copy's `tree_state` records.

const LENGTH_DELIMITED: u64 = 2;

/// The path prefixes of the sparse patterns in jj's `tree_state` file, a `TreeState` protobuf message: its field 3
/// is `SparsePatterns`, whose repeated field 1 holds the prefixes (`[""]` for a full workspace). `None` when field 3
/// is absent or the bytes are not a well-formed message. Other fields are skipped without being decoded: the file is
/// mostly `file_states` (field 2), about 1 MB for a repository of 13k files.
pub(crate) fn jj_sparse_prefixes(tree_state: &[u8]) -> Option<Vec<String>> {
    let mut prefixes: Option<Vec<String>> = None;
    walk(tree_state, |field, wire, payload| {
        if (field, wire) != (3, LENGTH_DELIMITED) {
            return Some(());
        }
        let list = prefixes.get_or_insert_with(Vec::new);
        walk(payload, |inner, wire, text| {
            if (inner, wire) == (1, LENGTH_DELIMITED) {
                list.push(String::from_utf8(text.to_vec()).ok()?);
            }
            Some(())
        })
    })?;
    prefixes
}

/// Calls `visit` with the number, wire type and payload of each field of the message in `bytes` (the payload is the
/// bytes of a length-delimited, fixed64 or fixed32 field, undecoded, and empty for a varint). `None` on a group wire type (3, 4) or any
/// other this walk does not know, on a truncation, or when `visit` gives `None`.
fn walk<'a>(mut bytes: &'a [u8], mut visit: impl FnMut(u64, u64, &'a [u8]) -> Option<()>) -> Option<()> {
    while !bytes.is_empty() {
        let key = varint(&mut bytes)?;
        let payload = match key & 7 {
            0 => varint(&mut bytes).map(|_| &[][..])?,
            1 => take(&mut bytes, 8)?,
            LENGTH_DELIMITED => {
                let len = usize::try_from(varint(&mut bytes)?).ok()?;
                take(&mut bytes, len)?
            }
            5 => take(&mut bytes, 4)?,
            _ => return None,
        };
        visit(key >> 3, key & 7, payload)?;
    }
    Some(())
}

fn varint(bytes: &mut &[u8]) -> Option<u64> {
    let mut value = 0;
    for shift in (0..64).step_by(7) {
        let (&byte, rest) = bytes.split_first()?;
        *bytes = rest;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

fn take<'a>(bytes: &mut &'a [u8], len: usize) -> Option<&'a [u8]> {
    let (head, rest) = bytes.split_at_checked(len)?;
    *bytes = rest;
    Some(head)
}
