//! Initializer previews use JavaScript UTF-16 length and its inclusive ellipsis boundary.

pub fn initializer_signature(value: &str) -> String {
    let units: Vec<u16> = value.encode_utf16().take(100).collect();
    format!(
        "= {}{}",
        String::from_utf16_lossy(&units),
        if units.len() >= 100 { "..." } else { "" }
    )
}
