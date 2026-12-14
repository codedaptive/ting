//! Decode the environment after the executable path and argv.

pub fn environment_bytes_from_procargs2(buf: &[u8]) -> Option<Vec<Vec<u8>>> {
    let argc = i32::from_ne_bytes(buf.get(..4)?.try_into().ok()?);
    let argc = usize::try_from(argc).ok()?;
    let mut rest = buf.get(4..)?;
    take_c_string(&mut rest)?;
    while rest.first() == Some(&0) {
        rest = &rest[1..];
    }
    for _ in 0..argc {
        take_c_string(&mut rest)?;
    }
    let mut environment = Vec::new();
    while !rest.is_empty() {
        let entry = take_c_string(&mut rest)?;
        if entry.is_empty() {
            break;
        }
        environment.push(entry.to_vec());
    }
    Some(environment)
}

fn take_c_string<'a>(rest: &mut &'a [u8]) -> Option<&'a [u8]> {
    let end = rest.iter().position(|byte| *byte == 0)?;
    let entry = &rest[..end];
    *rest = &rest[end + 1..];
    Some(entry)
}
